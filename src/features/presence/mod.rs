use crate::root::Root;
use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{Activity, Assets},
};

pub struct Presence(DiscordIpcClient);
const CLIENT_ID: &str = "1409736895440621610";

impl Presence {
    pub fn connect() -> Result<Self, Box<dyn std::error::Error>> {
        let mut c = DiscordIpcClient::new(CLIENT_ID);
        c.connect()?;
        Ok(Self(c))
    }

    pub fn set(
        &mut self,
        details: &str,
        state: &str,
        img: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        Ok(self.0.set_activity(
            Activity::new()
                .details(details)
                .state(state)
                .assets(Assets::new().large_image(img).large_text(details)),
        )?)
    }
}

impl Root {
    pub(crate) fn select(&mut self, name: &str, key: &str) {
        if self.presence.is_none() {
            self.presence = Presence::connect()
                .map_err(|e| eprintln!("discord: {e}"))
                .ok();
        }
        if let Some(p) = &mut self.presence {
            if p.set(name, "Online", key).is_err() {
                self.presence = None;
            }
        }
    }
}
