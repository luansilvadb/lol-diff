//! The network the robot sees: the builder's GET plus a cheap question of whether a file changed.

mod http;
mod recorded;
mod retry;

pub use http::HttpNetwork;
pub use recorded::RecordedNetwork;
pub use retry::Retrying;

use gamedata_builder::source::Source;

pub trait Network: Source {
    /// Something that changes when the file does (its ETag or Last-Modified), without fetching
    /// the file. None when the server gives neither.
    fn validator(&self, url: &str) -> gamedata_builder::Result<Option<String>>;
}
