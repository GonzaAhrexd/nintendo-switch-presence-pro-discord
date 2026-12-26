use crate::root::Root;
use crate::shared::store::System;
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

/// Cada consola es una app distinta en Discord: cambia el nombre del "Jugando a ...".
fn client_id(system: System) -> &'static str {
    match system {
        System::Switch1 => client_ids::SWITCH_1,
        System::Switch2 => client_ids::SWITCH_2,
    }
}

impl Presence {
    pub fn connect(system: System) -> Result<Self, Box<dyn std::error::Error>> {
        let mut c = DiscordIpcClient::new(client_id(system));
        c.connect()?;
        Ok(Self(c))
    }

    /// Conecta con el id del sistema y deja la presencia en "Home / Idle".
    pub fn connect_home(system: System) -> Option<Self> {
        let mut presence = Self::connect(system).ok()?;
        let _ = presence.set(
            "Home",
            "Idle",
            match system {
                System::Switch1 => "switch",
                System::Switch2 => "switch2",
            },
        );
        Some(presence)
    }

    pub fn close(&mut self) {
        let _ = self.0.close();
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
                    .large_image(IMG_URL.to_owned() + img + ".png?v=3")
                    .large_text(details),
            ),
        )?)
    }
}

impl Root {
    pub(crate) fn select(&mut self, name: &str, key: &str) {
        if self.presence.is_none() {
            self.presence = Presence::connect(self.store.system)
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
