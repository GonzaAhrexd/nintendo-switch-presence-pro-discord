use super::components::cards::{CARD_WIDTH, GameCard};
use crate::features::games::Game;
use crate::root::Root;
use gpui::{prelude::*, *};

const GRID_GAP: f32 = 16.0;
const MAX_COLUMNS: f32 = 7.0;

impl Root {
    pub(crate) fn grid(
        &self,
        title: &str,
        games: Vec<&Game>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let header = div()
            .text_2xl()
            .font_weight(FontWeight::BOLD)
            .child(title.to_string());

        let game_cards =
            div()
                .flex()
                .flex_wrap()
                .gap_4()
                .children(games.into_iter().enumerate().map(|(index, game)| {
                    let is_favorite = self.store.favorites.contains(&game.name);
                    let name_to_select = game.name.clone();
                    let img_key_to_select = game.img.clone();
                    let name_to_toggle = game.name.clone();

                    GameCard::new(index, game.name.clone(), game.img.clone(), is_favorite)
                        .on_select(cx.listener(move |this, _event, _window, _cx| {
                            this.select(&name_to_select, &img_key_to_select)
                        }))
                        .on_fav(cx.listener(move |this, _event, _window, cx| {
                            this.toggle_fav(&name_to_toggle);
                            cx.notify();
                        }))
                }));

        div().id("grid").size_full().overflow_y_scroll().child(
            div().w_full().flex().justify_center().p_6().child(
                div()
                    .w_full()
                    .max_w(px(MAX_COLUMNS * CARD_WIDTH + (MAX_COLUMNS - 1.0) * GRID_GAP))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(header)
                    .child(game_cards),
            ),
        )
    }

    pub(crate) fn toggle_fav(&mut self, game_name: &str) {
        let favorites = &mut self.store.favorites;
        match favorites.iter().position(|name| name == game_name) {
            Some(position) => {
                favorites.remove(position);
            }
            None => favorites.push(game_name.to_string()),
        }
        self.store.save();
    }
}
