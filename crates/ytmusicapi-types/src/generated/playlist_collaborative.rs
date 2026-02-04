// Example code that deserializes and serializes the model.
// extern crate serde;
// #[macro_use]
// extern crate serde_derive;
// extern crate serde_json;
//
// use generated_module::PlaylistCollaborative;
//
// fn main() {
//     let json = r#"{"answer": 42}"#;
//     let model: PlaylistCollaborative = serde_json::from_str(&json).unwrap();
// }

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct PlaylistCollaborative {
    pub id: String,
    pub title: String,
    pub owned: bool,
    #[serde(rename = "trackCount")]
    pub track_count: i64,
    pub year: String,
    pub description: String,
    pub duration: String,
    pub duration_seconds: i64,
    pub collaborators: Collaborators,
}

#[derive(Serialize, Deserialize)]
pub struct Collaborators {
    pub text: String,
    pub avatars: Vec<Avatar>,
}

#[derive(Serialize, Deserialize)]
pub struct Avatar {
    pub url: String,
}
