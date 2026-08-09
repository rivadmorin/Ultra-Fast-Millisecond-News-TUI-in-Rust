use crate::app::AppEvent;
use crate::db::{Db, NewsItem};
use futures::StreamExt;
use lazy_static::lazy_static;
use libp2p::{
    PeerId, SwarmBuilder, gossipsub,
    identity::Keypair,
    mdns, noise,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux,
};
use std::sync::{Arc, Mutex};

lazy_static! {
    pub static ref ACTIVE_PEER_IDS: Mutex<Vec<PeerId>> = Mutex::new(Vec::new());
    pub static ref RECENT_SYNC_URLS: Mutex<std::collections::HashSet<String>> =
        Mutex::new(std::collections::HashSet::new());
    pub static ref P2P_PUBLISH_TX: Mutex<Option<tokio::sync::mpsc::Sender<Vec<u8>>>> =
        Mutex::new(None);
    pub static ref LISTEN_ADDRESSES: Mutex<Vec<String>> = Mutex::new(Vec::new());
    pub static ref GOSSIPSUB_SENT_COUNT: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);
    pub static ref GOSSIPSUB_RECV_COUNT: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);
}

#[derive(NetworkBehaviour)]
pub struct NewsBehaviour {
    pub gossipsub: gossipsub::Behaviour,
    pub mdns: mdns::tokio::Behaviour,
}

pub fn get_or_create_keypair() -> Keypair {
    let path =
        if let Some(proj_dirs) = directories::ProjectDirs::from("com", "LiveNewsTUI", "LiveNews") {
            let db_dir = proj_dirs.data_local_dir();
            let _ = std::fs::create_dir_all(db_dir);
            db_dir.join("p2p_keypair.bin")
        } else {
            std::path::PathBuf::from("p2p_keypair.bin")
        };

    if path.exists() {
        if let Ok(bytes) = std::fs::read(&path) {
            if let Ok(key) = Keypair::from_protobuf_encoding(&bytes) {
                log::info!("Loaded existing P2P keypair from {:?}", path);
                return key;
            }
        }
    }

    let key = Keypair::generate_ed25519();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(bytes) = key.to_protobuf_encoding() {
        let _ = std::fs::write(&path, bytes);
        log::info!("Generated and saved new P2P keypair to {:?}", path);
    }
    key
}

pub fn publish_news_item(item: &NewsItem) {
    if let Ok(data) = serde_json::to_vec(item) {
        if let Some(tx) = &*P2P_PUBLISH_TX.lock().unwrap() {
            let tx = tx.clone();
            tokio::spawn(async move {
                let _ = tx.send(data).await;
            });
        }
    }
}

fn handle_mdns_event(
    event: mdns::Event,
    swarm: &mut libp2p::Swarm<NewsBehaviour>,
    event_tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
) {
    match event {
        mdns::Event::Discovered(list) => {
            for (peer_id, multiaddr) in list {
                log::info!("Discovered peer {} at {:?}", peer_id, multiaddr);
                swarm.add_peer_address(peer_id, multiaddr);
            }
            update_active_peers(swarm, event_tx);
        }
        mdns::Event::Expired(list) => {
            for (peer_id, multiaddr) in list {
                log::info!("Expired peer {} at {:?}", peer_id, multiaddr);
            }
            update_active_peers(swarm, event_tx);
        }
    }
}

fn handle_gossipsub_message(
    message: gossipsub::Message,
    db: &Arc<Db>,
    event_tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
) {
    if let Ok(item) = serde_json::from_slice::<NewsItem>(&message.data) {
        if item.title == "PING_TEST" {
            log::info!("Received diagnostic Gossipsub ping from peer");
            GOSSIPSUB_RECV_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            return;
        }

        let mut cache = RECENT_SYNC_URLS.lock().unwrap();
        if cache.insert(item.url.clone()) {
            if cache.len() > 200 {
                if let Some(first) = cache.iter().next().cloned() {
                    cache.remove(&first);
                }
            }
            log::info!("Received synced article via Gossipsub: {}", item.title);
            let item_clone = item.clone();
            if let Ok(_) = db.insert_item(item) {
                GOSSIPSUB_RECV_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let _ = event_tx.send(AppEvent::P2pNewsReceived(item_clone));
            }
        }
    }
}

pub async fn start_libp2p_node(
    local_key: Keypair,
    db: Arc<Db>,
    event_tx: tokio::sync::mpsc::UnboundedSender<AppEvent>,
    mut shutdown_rx: tokio::sync::broadcast::Receiver<()>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut swarm = SwarmBuilder::with_existing_identity(local_key)
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|key| {
            let message_authenticity = gossipsub::MessageAuthenticity::Signed(key.clone());
            let gossipsub_config = gossipsub::ConfigBuilder::default()
                .heartbeat_interval(std::time::Duration::from_secs(1))
                .published_message_ids_cache_time(std::time::Duration::from_secs(10))
                .duplicate_cache_time(std::time::Duration::from_secs(10))
                .max_transmit_size(262144)
                .build()
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
            let gossipsub = gossipsub::Behaviour::new(message_authenticity, gossipsub_config)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
            let mdns =
                mdns::tokio::Behaviour::new(mdns::Config::default(), key.public().to_peer_id())?;
            Ok(NewsBehaviour { gossipsub, mdns })
        })?
        .build();

    let topic = gossipsub::IdentTopic::new("live-news-sync");
    swarm.behaviour_mut().gossipsub.subscribe(&topic)?;

    let listen_addr = "/ip4/0.0.0.0/tcp/8379";
    match swarm.listen_on(listen_addr.parse()?) {
        Ok(_) => {
            log::info!("libp2p listening on TCP 8379");
        }
        Err(e) => {
            log::warn!(
                "Failed to bind libp2p to TCP 8379: {:?}. Falling back to ephemeral port...",
                e
            );
            swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;
        }
    }

    let (pub_tx, mut pub_rx) = tokio::sync::mpsc::channel::<Vec<u8>>(100);
    *P2P_PUBLISH_TX.lock().unwrap() = Some(pub_tx);

    loop {
        tokio::select! {
            _ = shutdown_rx.recv() => {
                log::info!("libp2p swarm node shutting down gracefully...");
                break;
            }
            event = swarm.select_next_some() => match event {
                SwarmEvent::Behaviour(NewsBehaviourEvent::Mdns(mdns_event)) => {
                    handle_mdns_event(mdns_event, &mut swarm, &event_tx);
                }
                SwarmEvent::Behaviour(NewsBehaviourEvent::Gossipsub(gossipsub::Event::Message { message, .. })) => {
                    handle_gossipsub_message(message, &db, &event_tx);
                }
                SwarmEvent::NewListenAddr { address, .. } => {
                    log::info!("Local node listening on address: {:?}", address);
                    if let Ok(mut addrs) = LISTEN_ADDRESSES.lock() {
                        let addr_str = address.to_string();
                        if !addrs.contains(&addr_str) {
                            addrs.push(addr_str);
                        }
                    }
                }
                _ => {}
            },
            msg = pub_rx.recv() => {
                if let Some(data) = msg {
                    let topic = gossipsub::IdentTopic::new("live-news-sync");
                    if let Err(e) = swarm.behaviour_mut().gossipsub.publish(topic, data) {
                        log::error!("Gossipsub publish error: {:?}", e);
                    } else {
                        GOSSIPSUB_SENT_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    }
                }
            }
        }
    }
    Ok(())
}

fn update_active_peers(
    swarm: &libp2p::Swarm<NewsBehaviour>,
    event_tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
) {
    let mut list = ACTIVE_PEER_IDS.lock().unwrap();
    *list = swarm
        .behaviour()
        .gossipsub
        .all_peers()
        .map(|(id, _)| *id)
        .collect();
    log::info!("Updated active peer list: {} connected peers", list.len());
    let _ = event_tx.send(AppEvent::P2pPeersUpdated);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p2p_message_serialization() {
        let item = NewsItem {
            url: "https://example.com/test-article".to_string(),
            title: "PING_TEST".to_string(),
            description: Some("Diagnostic Ping".to_string()),
            category: "test".to_string(),
            timestamp: 1234567890,
            source: "Test".to_string(),
            formatted_time: String::new(),
            formatted_source: String::new(),
            read: false,
        };

        let serialized = serde_json::to_vec(&item).expect("Failed to serialize");
        let deserialized: NewsItem =
            serde_json::from_slice(&serialized).expect("Failed to deserialize");
        assert_eq!(item.url, deserialized.url);
        assert_eq!(item.title, deserialized.title);
        assert_eq!(item.description, deserialized.description);
    }
}
