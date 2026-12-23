use crate::root::Root;
use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{Activity, Assets},
};

pub struct Presence(DiscordIpcClient);

mod client_ids {
    pub const SWITCH_1: &str = "1409736895440621610";
    pub const SWITCH_2: &str = "1585345735782699062";
}

const IMG_URL: &str = "https://raw.githubusercontent.com/GonzaAhrexd/nintendo-switch-presence-pro-discord/refs/heads/rust-build/public/games/";

impl Presence {
    pub fn connect() -> Result<Self, Box<dyn std::error::Error>> {
        let mut c = DiscordIpcClient::new(client_ids::SWITCH_2);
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
            Activity::new().details(details).state(state).assets(
                Assets::new()
                    .large_image(IMG_URL.to_owned() + img + ".png")
                    .large_text("Testing"),
            ),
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
