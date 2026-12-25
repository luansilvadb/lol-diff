#[derive(Debug, thiserror::Error)]
pub enum KitError {
    #[error("{0}: the file has no character record")]
    NoRecord(String),
    #[error("{champion}: {what} is missing from the record")]
    Missing { champion: String, what: &'static str },
}
