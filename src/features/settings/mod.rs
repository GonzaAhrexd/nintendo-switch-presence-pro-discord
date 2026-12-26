mod components;

use crate::features::presence::Presence;
use crate::root::Root;
use crate::shared::store::System;
use components::SystemCard;
use gpui::{prelude::*, *};

/// (sistema, nombre que se muestra, nombre de la imagen en public/consoles/)
const SYSTEMS: [(System, &str, &str); 2] = [
    (System::Switch1, "Nintendo Switch", "switch1"),
    (System::Switch2, "Nintendo Switch 2", "switch2"),
];

impl Root {
    pub(crate) fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let system_cards =
            div()
                .flex()
                .gap_4()
                .children(SYSTEMS.into_iter().enumerate().map(
                    |(index, (system, title, image))| {
                        SystemCard::new(index, title, image, self.store.system == system).on_select(
                            cx.listener(move |this, _event, _window, cx| {
                                this.set_system(system);
                                cx.notify();
                            }),
                        )
                    },
                ));

        div().id("settings").size_full().overflow_y_scroll().child(
            div().w_full().flex().justify_center().p_6().child(
                div()
                    .w_full()
                    .max_w(px(560.0))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .child("Settings"),
                    )
                    .child(div().text_lg().child("System"))
                    .child(system_cards),
            ),
        )
    }

    /// Guarda el sistema y reconecta a Discord con el id de esa consola.
    pub(crate) fn set_system(&mut self, system: System) {
        if self.store.system == system {
            return;
        }
        self.store.system = system;
        self.store.save();

        if let Some(old) = &mut self.presence {
            old.close();
        }
        self.presence = Presence::connect_home(system);
    }
}
