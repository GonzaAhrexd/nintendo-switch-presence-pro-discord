use super::components::cards::{CARD_W, GameCard};
use crate::features::games::Game;
use crate::root::Root;
use gpui::{prelude::*, *};

const GAP: f32 = 16.0;
const COLS: f32 = 7.0; // columnas máximas

impl Root {
    pub(crate) fn grid(
        &self,
        title: &str,
        list: Vec<&Game>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let header = div()
            .text_2xl()
            .font_weight(FontWeight::BOLD)
            .child(title.to_string());

        let cards = div()
            .flex()
            .flex_wrap()
            .gap_4()
            .children(list.into_iter().enumerate().map(|(i, g)| {
                let fav = self.store.favorites.contains(&g.name);
                let (sel_name, sel_key, fav_name) = (g.name.clone(), g.img.clone(), g.name.clone());

                GameCard::new(i, g.name.clone(), g.img.clone(), fav)
                    .on_select(cx.listener(move |this, _, _, _| this.select(&sel_name, &sel_key)))
                    .on_fav(cx.listener(move |this, _, _, cx| {
                        this.toggle_fav(&fav_name);
                        cx.notify();
                    }))
            }));

        div().id("grid").size_full().overflow_y_scroll().child(
            div().w_full().flex().justify_center().p_6().child(
                div()
                    .w_full()
                    .max_w(px(COLS * CARD_W + (COLS - 1.0) * GAP))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(header)
                    .child(cards),
            ),
        )
    }

    pub(crate) fn toggle_fav(&mut self, name: &str) {
        let f = &mut self.store.favorites;
        match f.iter().position(|n| n == name) {
            Some(i) => {
                f.remove(i);
            }
            None => f.push(name.to_string()),
        }
        self.store.save();
    }
}
