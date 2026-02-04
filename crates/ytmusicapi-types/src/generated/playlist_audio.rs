// Example code that deserializes and serializes the model.
// extern crate serde;
// #[macro_use]
// extern crate serde_derive;
// extern crate serde_json;
//
// use generated_module::PlaylistAudio;
//
// fn main() {
//     let json = r#"{"answer": 42}"#;
//     let model: PlaylistAudio = serde_json::from_str(&json).unwrap();
// }

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistAudio {
    pub id: String,
    pub title: String,
    pub owned: bool,
    pub track_count: i64,
}
