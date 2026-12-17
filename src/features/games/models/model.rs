use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Game {
    pub name: String,
    pub img: String,
    pub franchise: String,
    pub console: String,
}

pub fn load() -> Vec<Game> {
    serde_json::from_str(include_str!("../../../../games.json")).unwrap()
}
