use crate::features::games::Game;
use crate::root::Root;
use gpui::{prelude::*, *};
use std::path::PathBuf;

const CARD_W: f32 = 150.;
const GAP: f32 = 16.;
const COLS: f32 = 7.; // columnas máximas

impl Root {
    pub(crate) fn grid(&self, title: &str, list: Vec<&Game>, cx: &mut Context<Self>) -> impl IntoElement {
        let (card, hover) = (rgb(0x27272a), rgb(0x3f3f46));

        let header = div().text_2xl().font_weight(FontWeight::BOLD).child(title.to_string());

        let cards = div().flex().flex_wrap().gap_4().children(list.into_iter().enumerate().map(|(i, g)| {
            let (name, key, fav_name) = (g.name.clone(), g.img.clone(), g.name.clone());
            let fav = self.store.favorites.contains(&g.name);
            div()
                .relative()
                .w(px(CARD_W))
                .rounded_xl()
                .bg(card)
                .overflow_hidden()
                .child(
                    div()
                        .id(("game", i))
                        .cursor_pointer()
                        .hover(move |d| d.bg(hover))
                        .on_click(cx.listener(move |this, _, _, _| this.select(&name, &key)))
                        .child(
                            div().w_full().h(px(112.)).overflow_hidden().child(
                                img(PathBuf::from(format!("public/games/{}.png", g.img)))
                                    .w_full()
                                    .h(px(112.))
                                    .object_fit(ObjectFit::Cover),
                            ),
                        )
                        .child(
                            div()
                                .h(px(56.))
                                .px_2()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(div().text_sm().text_center().line_clamp(2).text_ellipsis().child(g.name.clone())),
                        ),
                )
                .child(
                    div()
                        .id(("fav", i))
                        .absolute()
                        .top_2()
                        .right_2()
                        .px_2()
                        .rounded_full()
                        .bg(rgba(0x00000088))
                        .cursor_pointer()
                        .text_color(if fav { rgb(0xfacc15) } else { rgb(0xa1a1aa) })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_fav(&fav_name);
                            cx.notify();
                        }))
                        .child(if fav { "★" } else { "☆" }),
                )
        }));

        div().id("grid").size_full().overflow_y_scroll().child(
            div().w_full().flex().justify_center().p_6().child(
                div()
                    .w_full()
                    .max_w(px(COLS * CARD_W + (COLS - 1.) * GAP))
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