// Example code that deserializes and serializes the model.
// extern crate serde;
// #[macro_use]
// extern crate serde_derive;
// extern crate serde_json;
//
// use generated_module::Explore;
//
// fn main() {
//     let json = r#"{"answer": 42}"#;
//     let model: Explore = serde_json::from_str(&json).unwrap();
// }

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Explore {
    pub new_releases: Vec<NewRelease>,
    pub moods_and_genres: Vec<MoodsAndGenre>,
    pub top_episodes: Vec<TopEpisode>,
    pub trending: Trending,
    pub new_videos: Vec<NewVideo>,
}

#[derive(Serialize, Deserialize)]
pub struct MoodsAndGenre {
    pub title: String,
    pub params: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewRelease {
    pub title: String,
    #[serde(rename = "type")]
    pub new_release_type: String,
    pub artists: Vec<Podcast>,
    pub browse_id: String,
    pub audio_playlist_id: String,
    pub thumbnails: Vec<Thumbnail>,
    pub is_explicit: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Podcast {
    pub id: Option<String>,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
pub struct Thumbnail {
    pub url: String,
    pub width: i64,
    pub height: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewVideo {
    pub title: String,
    pub video_id: String,
    pub artists: Vec<Podcast>,
    pub playlist_id: Option<serde_json::Value>,
    pub thumbnails: Vec<Thumbnail>,
    pub views: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopEpisode {
    pub title: String,
    pub description: String,
    pub duration: String,
    pub video_id: String,
    pub browse_id: String,
    pub video_type: String,
    pub date: String,
    pub thumbnails: Vec<Thumbnail>,
    pub podcast: Podcast,
}

#[derive(Serialize, Deserialize)]
pub struct Trending {
    pub playlist: String,
    pub items: Vec<Item>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub title: String,
    pub video_id: String,
    pub video_type: String,
    pub playlist_id: String,
    pub thumbnails: Vec<Thumbnail>,
    pub is_explicit: Option<bool>,
    pub artists: Option<Vec<Podcast>>,
    pub views: Option<String>,
    pub podcast: Option<Podcast>,
    pub browse_id: Option<String>,
    pub date: Option<String>,
}
