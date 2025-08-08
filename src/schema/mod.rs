mod artist;
mod collection;
mod release;
mod source;

pub use artist::Artist;
pub use collection::Collection;
pub use release::Release;
pub use source::Source;

pub const COLLECTION_FILE: &str = "collection.json";
