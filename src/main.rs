mod app;
mod config;
mod db;
mod rss_parser;
mod fetcher;
mod p2p;
mod weather;
mod intel;
mod scraper;
mod sources;
mod ui;

use app::{App, AppEvent, ViewMode};
use config::Config;
use db::Db;
use directories::ProjectDirs;
use simplelog::{Config as LogConfig, LevelFilter, WriteLogger};
use std::fs::File;
use std::{error::Error, io, sync::Arc};

use crossterm::{
    event::{self, Event as CEvent},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use tokio::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let log_path = if let Some(proj_dirs) = ProjectDirs::from("com", "LiveNewsTUI", "LiveNews") {
        let log_dir = proj_dirs.data_local_dir();
        let _ = std::fs::create_dir_all(log_dir);
        log_dir.join("live_news_tui.log")
    } else {
        std::path::PathBuf::from("live_news_tui.log")
    };
    if let Ok(file) = File::create(log_path) {
        let _ = WriteLogger::init(LevelFilter::Info, LogConfig::default(), file);
    }

    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen);
        original_hook(panic_info);
    }));

    let config = Config::load();

    let db_path = if let Some(proj_dirs) = ProjectDirs::from("com", "LiveNewsTUI", "LiveNews") {
        let db_dir = proj_dirs.data_local_dir();
        let _ = std::fs::create_dir_all(db_dir);
        db_dir.join("news.db")
    } else {
        std::path::PathBuf::from("news.db")
    };

    let db = Arc::new(Db::new(db_path)?);

    let db_cleanup = Arc::clone(&db);
    let policy = config.retention.clone();
    tokio::spawn(async move {
        // Run auto-cleanup check on startup
        if let Ok(size_bytes) = db_cleanup.get_db_size() {
            if size_bytes > 500 * 1024 * 1024 {
                log::info!(
                    "Database size exceeds 500 MB ({:.2} MB). Running startup cleanup and vacuum...",
                    size_bytes as f64 / 1024.0 / 1024.0
                );
                let _ = db_cleanup.cleanup_old_data(&policy);
                let _ = db_cleanup.vacuum();
            } else {
                let _ = db_cleanup.cleanup_old_data(&policy);
            }
        } else {
            let _ = db_cleanup.cleanup_old_data(&policy);
        }
    });

    let (shutdown_tx, _) = tokio::sync::broadcast::channel::<()>(1);

    let local_keypair = p2p::get_or_create_keypair();
    let local_peer_id = local_keypair.public().to_peer_id();

    let fetch_db = Arc::clone(&db);
    let fetch_config = config.clone();
    let fetcher_shutdown_rx = shutdown_tx.subscribe();
    tokio::spawn(async move {
        fetcher::start_fetcher(fetch_db, fetch_config, local_peer_id, fetcher_shutdown_rx).await;
    });

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    
    let p2p_db = Arc::clone(&db);
    let p2p_tx = tx.clone();
    let p2p_key = local_keypair.clone();
    let p2p_shutdown_rx = shutdown_tx.subscribe();
    tokio::spawn(async move {
        if let Err(e) = p2p::start_libp2p_node(p2p_key, p2p_db, p2p_tx, p2p_shutdown_rx).await {
            log::error!("libp2p node error: {:?}", e);
        }
    });
    let tick_rate = Duration::from_millis(200);

    let tick_tx = tx.clone();
    let mut tick_shutdown_rx = shutdown_tx.subscribe();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = tokio::time::sleep(tick_rate) => {
                    if tick_tx.send(AppEvent::Tick).is_err() {
                        break;
                    }
                }
                _ = tick_shutdown_rx.recv() => {
                    break;
                }
            }
        }
    });

    let key_tx = tx.clone();
    tokio::spawn(async move {
        loop {
            #[allow(clippy::collapsible_if)]
            if let Ok(true) = crossterm::event::poll(Duration::from_millis(100)) {
                if let Ok(CEvent::Key(key)) = event::read() {
                    if key_tx.send(AppEvent::Input(key)).is_ok() {
                        // Successfully sent
                    }
                }
            }
        }
    });

    let mut app = App::new(db, config.clone());
    app.event_tx = Some(tx.clone());
    app.on_tick();

    // Trigger initial fetches immediately on startup
    app.fetch_weather_async();
    if let Some(brief) = intel::load_cached_brief() {
        app.ai_brief = Some(brief);
    } else {
        app.fetch_brief_async();
    }

    // Periodic Background Fetch Loops
    let weather_tx = tx.clone();
    let mut weather_shutdown_rx = shutdown_tx.subscribe();
    tokio::spawn(async move {
        // Initial delay
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(30)) => {}
            _ = weather_shutdown_rx.recv() => return,
        }
        loop {
            let current_config = Config::load();
            let lat = current_config.weather_latitude;
            let lon = current_config.weather_longitude;
            if let Ok(w) = weather::fetch_weather(lat, lon).await {
                let _ = weather_tx.send(AppEvent::WeatherResult(w));
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(30 * 60)) => {}
                _ = weather_shutdown_rx.recv() => break,
            }
        }
    });

    let brief_tx = tx.clone();
    let brief_db = Arc::clone(&app.db);
    let mut brief_shutdown_rx = shutdown_tx.subscribe();
    tokio::spawn(async move {
        // Initial delay
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(40)) => {}
            _ = brief_shutdown_rx.recv() => return,
        }
        loop {
            let current_config = Config::load();
            if let Ok(b) = intel::generate_brief(Arc::clone(&brief_db), &current_config).await {
                let _ = brief_tx.send(AppEvent::BriefResult(b));
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(60 * 60)) => {}
                _ = brief_shutdown_rx.recv() => break,
            }
        }
    });

    loop {
        terminal.draw(|f| ui::draw(f, &mut app))?;

        if let Some(event) = rx.recv().await {
            match event {
                AppEvent::Input(key) => app.on_key(key),
                AppEvent::Tick => app.on_tick(),
                AppEvent::DbResult(items) => app.on_db_result(items),
                AppEvent::BriefResult(brief) => {
                    app.ai_brief = Some(brief);
                }
                AppEvent::WeatherResult(weather) => {
                    app.weather_data = Some(weather);
                }
                AppEvent::P2pNewsReceived(item) => {
                    log::info!("P2P received synced item: {}", item.title);
                    app.on_tick();
                }
                AppEvent::P2pPeersUpdated => {
                    if app.view_mode == ViewMode::Insights {
                        app.load_insights_data();
                    }
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    let _ = shutdown_tx.send(());
    tokio::time::sleep(Duration::from_millis(150)).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
