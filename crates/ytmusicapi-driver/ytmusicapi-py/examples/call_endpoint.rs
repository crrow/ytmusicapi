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

// Example demonstrating the generic call() method
//
// Run with: cargo run --package ytmusicapi-py --example test_call
//
// Note: Requires YTMUSIC_COOKIE environment variable to be set

use ytmusicapi_py::{Result, YTMusic};
use ytmusicapi_types::account_info::{AccountInfoEndpoint, AccountInfoRequest};

fn main() -> Result<()> {
    // Get cookie from environment
    let cookie =
        std::env::var("YTMUSIC_COOKIE").expect("YTMUSIC_COOKIE environment variable not set");

    // Create client
    let client = YTMusic::new(&cookie)?;

    // Test: Using the new generic call() method
    println!("Testing generic call() method...");
    let request = AccountInfoRequest;
    let account_info = client.call::<AccountInfoEndpoint>(request)?;
    println!("Account Info: {:#?}", account_info);

    println!("\n✅ Works!");

    Ok(())
}
