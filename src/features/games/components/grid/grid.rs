use super::components::cards::{CARD_WIDTH, GameCard};
use crate::{features::games::Game, root::Root};
use crate::shared::components::input::Input;
use crate::shared::components::select::Select;
use crate::shared::store::System;
use crate::shared::theme::theme::Theme;
use gpui::{prelude::*, *};

const GRID_GAP: f32 = 16.0;
const MAX_COLUMNS: f32 = 7.0;

impl Root {
    pub(crate) fn grid(
        &self,
        title: &str,
        mut games: Vec<&Game>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let query = self.search_input.read(cx).value().to_lowercase();
        let franchise = {
            let select = self.franchise_select.read(cx);
            (select.selected_index() != 0).then(|| select.selected().to_string())
        };

        games.sort_by_cached_key(|game| game.name.to_lowercase());
        if !self.sort_asc {
            games.reverse();
        }
        let show_switch_2_games = self.store.system == System::Switch2;
        let games = games.into_iter().filter(|game| {
            (show_switch_2_games || game.console != "sw2")
                && game.name.to_lowercase().contains(&query)
                && franchise
                    .as_deref()
                    .is_none_or(|name| game.franchise == name)
        });

        let sort_button = div()
            .id("sort")
            .px_4()
            .py_2()
            .rounded_full()
            .bg(theme.surface)
            .text_sm()
            .cursor_pointer()
            .hover(|style| style.bg(theme.surface_hover))
            .on_click(cx.listener(|this, _event, _window, cx| {
                this.sort_asc = !this.sort_asc;
                cx.notify();
            }))
            .child(if self.sort_asc { "A-Z ▲" } else { "Z-A ▼" });

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .child(title.to_string()),
            )
            .child(sort_button);

        let search_box = Input::new(&self.search_input)
            .flex_1()
            .h(px(40.0))
            .px_3()
            .rounded_lg()
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .text_color(theme.text)
            .text_sm();

        let franchise_select = Select::new(&self.franchise_select)
            .flex_1()
            .h(px(40.0))
            .px_3()
            .rounded_lg()
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .text_color(theme.text)
            .text_sm();

        let filters = div()
            .flex()
            .gap_4()
            .child(search_box)
            .child(franchise_select);

        let game_cards = div()
            .flex()
            .flex_wrap()
            .gap_4()
            .children(games.enumerate().map(|(index, game)| {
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
                    .child(filters)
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
