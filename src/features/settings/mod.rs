mod components;

use crate::features::presence::Presence;
use crate::root::Root;
use crate::shared::store::System;
use crate::shared::theme::theme::Theme;
use components::SystemCard;
use gpui::{prelude::*, *};

/// (sistema, nombre que se muestra, nombre de la imagen en public/consoles/)
const SYSTEMS: [(System, &str, &str); 2] = [
    (System::Switch1, "Nintendo Switch", "switch1"),
    (System::Switch2, "Nintendo Switch 2", "switch2"),
];

impl Root {
    pub(crate) fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();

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

        let dark_mode_row = div()
            .id("dark-mode")
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px_4()
            .py_3()
            .rounded_xl()
            .cursor_pointer()
            .on_click(cx.listener(|this, _event, _window, cx| {
                this.set_dark_mode(!this.store.dark_mode, cx);
            }))
            .child("Dark mode")
            .child(switch(self.store.dark_mode, theme));

        div().id("settings").size_full().overflow_y_scroll().child(
            div().w_full().flex().justify_center().p_6().child(
                div()
                    .w_full()
                    .max_w(px(800.0))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .child("Settings"),
                    )
                    .child(dark_mode_row)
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

    /// Guarda el modo y cambia la paleta de toda la app.
    pub(crate) fn set_dark_mode(&mut self, dark_mode: bool, cx: &mut Context<Self>) {
        self.store.dark_mode = dark_mode;
        self.store.save();
        cx.set_global(Theme::new(dark_mode));
        cx.notify();
    }
}
/// Interruptor tipo "ON/OFF": una pastilla con un círculo que se mueve.
fn switch(is_on: bool, theme: Theme) -> impl IntoElement {
    div()
        .w(px(44.0))
        .h(px(24.0))
        .flex()
        .items_center()
        .rounded_full()
        .bg(if is_on { theme.accent } else { theme.border })
        .child(
            div()
                .ml(px(if is_on { 22.0 } else { 2.0 }))
                .size(px(20.0))
                .rounded_full()
                .bg(rgb(0xffffff)),
        )
}
