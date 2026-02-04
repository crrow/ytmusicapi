use serde::Serialize;
use serde_json::Value;

mod error;

pub use error::{Error, Result};
use tracing::{debug, instrument};
pub use ytmusicapi_types::AccountInfo;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(untagged)]
pub enum AccountInfoResponse {
    Parsed(AccountInfo),
    Source(Value),
}

pub struct YTMusic {
    inner: ytmusicapi_sys::YTMusic,
}

impl YTMusic {
    pub fn new(cookie: &str) -> Result<Self> {
        let inner = ytmusicapi_sys::YTMusic::new(cookie)
            .map_err(|message| Error::PythonCall { message })?;
        Ok(Self { inner })
    }

    /// Get account information.
    ///
    /// # Arguments
    ///
    /// * `source` - If true, returns raw API response. If false, returns
    ///   Python-parsed result.
    #[instrument("get_account_info", skip(self))]
    pub fn get_account_info(&self, source: bool) -> Result<AccountInfoResponse> {
        let response = self
            .inner
            .get_account_info(source)
            .map_err(|message| Error::PythonCall { message })?;

        if source {
            Ok(AccountInfoResponse::Source(response))
        } else {
            // Python has already parsed it, just deserialize into AccountInfo
            debug!("Response JSON: {}", response);
            let parsed = serde_json::from_value(response)
                .map_err(|source| Error::ParseResponse { source })?;
            Ok(AccountInfoResponse::Parsed(parsed))
        }
    }
}
