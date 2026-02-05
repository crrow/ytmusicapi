// Copyright 2025 Crrow
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use serde_json::Value;

mod error;

pub use error::{Error, Result};
use tracing::instrument;
pub use ytmusicapi_types::endpoint::{CallStub, Endpoint};

pub struct YTMusic {
    inner: ytmusicapi_sys::YTMusic,
}

impl YTMusic {
    pub fn new(cookie: &str) -> Result<Self> {
        let inner = ytmusicapi_sys::YTMusic::new(cookie)
            .map_err(|message| Error::PythonCall { message })?;
        Ok(Self { inner })
    }

    /// Call any ytmusicapi endpoint with type-safe request/response.
    ///
    /// # Type Parameters
    ///
    /// * `E` - The endpoint type that defines the request/response types and
    ///   function name
    ///
    /// # Arguments
    ///
    /// * `request` - The request parameters for this endpoint
    ///
    /// # Example
    ///
    /// ```ignore
    /// use ytmusicapi_types::account_info::AccountInfoEndpoint;
    ///
    /// let client = YTMusic::new(cookie)?;
    /// let account = client.call::<AccountInfoEndpoint>("".into())?;
    /// ```
    #[instrument("call_endpoint", skip(self, request), fields(endpoint = E::FUNCTION_NAME))]
    pub fn call<E>(&self, request: E::Request) -> Result<E::Response>
    where
        E: Endpoint,
    {
        // 1. Serialize request to JSON
        let mut args =
            serde_json::to_value(&request).map_err(|source| Error::SerializeRequest { source })?;

        // Handle unit struct serialization (null -> empty array)
        // Unit structs serialize to null, but Python expects an array or object
        if args.is_null() {
            args = serde_json::json!([]);
        }

        // 2. Call Python method
        let response = self
            .inner
            .call_method(E::FUNCTION_NAME, args)
            .map_err(|message| Error::PythonCall { message })?;

        // 3. Deserialize response
        serde_json::from_value(response).map_err(|source| Error::ParseResponse { source })
    }

    /// Call any ytmusicapi method by name with raw JSON arguments.
    ///
    /// Unlike [`call`], this does not require a compile-time endpoint type.
    /// Arguments are passed directly to the Python method.
    #[instrument("call_raw", skip(self, args), fields(method = %method))]
    pub fn call_raw(&self, method: &str, args: Value) -> Result<Value> {
        self.inner
            .call_method(method, args)
            .map_err(|message| Error::PythonCall { message })
    }
}

impl CallStub for YTMusic {
    type Error = Error;

    fn call_typed<E>(&self, request: E::Request) -> Result<E::Response>
    where
        E: Endpoint,
    {
        self.call::<E>(request)
    }

    fn serialize_error(&self, source: serde_json::Error) -> Error {
        Error::SerializeRequest { source }
    }

    // All endpoint methods automatically available via default implementations
}
