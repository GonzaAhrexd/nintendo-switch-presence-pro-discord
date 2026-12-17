use crate::features::games::Game;
use crate::root::Root;
use gpui::{ prelude::*, * };
use std::path::PathBuf;

impl Root {
    pub(crate) fn grid(&self, list: Vec<&Game>, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("grid")
            .size_full()
            .p_6()
            .flex()
            .flex_wrap()
            .content_start()
            .gap_4()
            .overflow_y_scroll()
            .children(
                list
                    .into_iter()
                    .enumerate()
                    .map(|(i, g)| {
                        let (name, key, fav_name) = (g.name.clone(), g.img.clone(), g.name.clone());
                        let fav = self.store.favorites.contains(&g.name);
                        div()
                            .relative()
                            .w(px(160.0))
                            .rounded_xl()
                            .bg(rgb(0x27272a))
                            .overflow_hidden()
                            .child(
                                div()
                                    .id(("game", i))
                                    .cursor_pointer()
                                    .hover(|d| d.bg(rgb(0x3f3f46)))
                                    .on_click(
                                        cx.listener(move |this, _, _, _| this.select(&name, &key))
                                    )
                                    .child(
                                        img(PathBuf::from(format!("public/games/{}.png", g.img)))
                                            .w_full()
                                            .h(px(120.0))
                                            .object_fit(ObjectFit::Cover)
                                    )
                                    .child(div().p_3().text_center().child(g.name.clone()))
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
                                    .on_click(
                                        cx.listener(move |this, _, _, cx| {
                                            this.toggle_fav(&fav_name);
                                            cx.notify();
                                        })
                                    )
                                    .child(if fav { "★" } else { "☆" })
                            )
                    })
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
