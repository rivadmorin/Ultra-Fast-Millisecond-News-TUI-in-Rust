//! Asynchronous streaming RSS/XML parser module powered by `quick-xml`.

use futures::Future;
use quick_xml::events::*;
use quick_xml::reader::*;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::io::AsyncRead;
use tokio::io::BufReader;
use tokio_stream::Stream;

/// Represents a single parsed XML node, containing its tag name and any extracted text or CDATA content.
pub struct XmlNode {
    pub tag: String,
    pub value: Option<String>,
    pub cdata: Option<String>,
}

impl XmlNode {
    /// Creates a new empty `XmlNode` with the given tag name.
    fn new(tag: String) -> Self {
        XmlNode {
            tag,
            value: None,
            cdata: None,
        }
    }
}

const XML_KEY_ITEM: &str = "item";

/// A trait for items that can be incrementally populated from an XML stream.
/// This allows for memory-efficient stream parsing without loading the entire document.
pub trait GradualRssItem {
    /// Initializes a new, empty instance of the item.
    fn init() -> Self;
    /// Populates the item's fields using data from the provided `XmlNode`.
    fn populate(&mut self, node: XmlNode);
}

/// An asynchronous stream parser for RSS feeds.
/// Extracts items of type `T` from an `AsyncRead` source `R`.
pub struct RssParser<T, R> {
    reader: Reader<BufReader<R>>,
    _phantom: std::marker::PhantomData<T>,
}

impl<T: GradualRssItem, R: AsyncRead + Unpin> RssParser<T, R> {
    /// Creates a new `RssParser` reading from the given asynchronous input stream.
    pub async fn new(input: R) -> Self {
        let buffer = BufReader::new(input);
        let reader = Reader::from_reader(buffer);
        RssParser {
            reader,
            _phantom: std::marker::PhantomData,
        }
    }

    /// Advances the stream to parse and return the next RSS item.
    /// Yields `None` when the end of the stream is reached.
    pub async fn next(&mut self) -> Option<T> {
        // Stack to maintain the hierarchy of currently open XML tags
        let mut node_stacks: Vec<XmlNode> = Vec::new();
        let mut processing: Option<T> = None;
        let mut buf = Vec::new();

        // Process XML events asynchronously as they are read from the stream
        while let Ok(event) = self.reader.read_event_into_async(&mut buf).await {
            match event {
                Event::Start(name) => {
                    let tag = String::from_utf8_lossy(name.as_ref()).to_lowercase();
                    // When an <item> tag is encountered, initialize a new processing item
                    if tag == XML_KEY_ITEM {
                        processing = Some(T::init());
                    }
                    node_stacks.push(XmlNode::new(tag));
                }
                Event::End(name) => {
                    let tag = String::from_utf8_lossy(name.as_ref()).to_lowercase();
                    // When an <item> tag is encountered, initialize a new processing item
                    if tag == XML_KEY_ITEM {
                        break;
                    }
                    // As tags close, pop them from the stack and populate the processing item if active
                    if let (Some(node), Some(raw_item)) = (node_stacks.pop(), processing.as_mut()) {
                        raw_item.populate(node);
                    }
                }
                Event::CData(content) => {
                    // Capture CDATA content and attach it to the current open tag
                    if let Some(item) = node_stacks.last_mut() {
                        item.cdata = content.decode().ok().map(|s| s.into_owned());
                    }
                }
                Event::Text(cmt) => {
                    // Capture CDATA content and attach it to the current open tag
                    if let Some(item) = node_stacks.last_mut() {
                        item.value = cmt.decode().ok().map(|s| s.into_owned()); // Capture standard text content
                    }
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        processing
    }
}

impl<T: GradualRssItem + Unpin, R: AsyncRead + Unpin> Stream for RssParser<T, R> {
    type Item = T;

    /// Poll next item from asynchronous RSS XML stream.
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let fut = self.next();
        let mut pinned_future = Box::pin(fut);
        Pin::new(&mut pinned_future).poll(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[derive(Debug, PartialEq)]
    struct TestRssItem {
        title: Option<String>,
        description: Option<String>,
    }

    impl GradualRssItem for TestRssItem {
        fn init() -> Self {
            TestRssItem {
                title: None,
                description: None,
            }
        }
        fn populate(&mut self, node: XmlNode) {
            match node.tag.as_str() {
                "title" => self.title = node.value.or(node.cdata),
                "description" => self.description = node.value.or(node.cdata),
                _ => {}
            }
        }
    }

    #[tokio::test]
    async fn test_parse_rss_item() {
        let sample = r#"<rss><channel><item><title>Hello</title><description>World</description></item></channel></rss>"#;
        let cursor = Cursor::new(sample.as_bytes());
        let mut parser = RssParser::<TestRssItem, _>::new(cursor).await;
        let item = parser.next().await.unwrap();
        assert_eq!(item.title, Some("Hello".to_string()));
        assert_eq!(item.description, Some("World".to_string()));
    }
}
