use snafu::Snafu;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("Python call failed: {message}"))]
    PythonCall { message: String },
    #[snafu(display("Failed to parse response: {source}"))]
    ParseResponse { source: serde_json::Error },
}
