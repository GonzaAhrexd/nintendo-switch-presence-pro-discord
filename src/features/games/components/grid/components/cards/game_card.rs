use gpui::{prelude::*, *};
use std::path::PathBuf;

pub(crate) const CARD_W: f32 = 150.0;

const BG: u32 = 0x27272a;
const BG_HOVER: u32 = 0x3f3f46;

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub(crate) struct GameCard {
    id: usize,
    name: String,
    img: String,
    fav: bool,
    on_select: Handler,
    on_fav: Handler,
}

impl GameCard {
    pub(crate) fn new(id: usize, name: String, img: String, fav: bool) -> Self {
        Self {
            id,
            name,
            img,
            fav,
            on_select: Box::new(|_, _, _| {}),
            on_fav: Box::new(|_, _, _| {}),
        }
    }

    pub(crate) fn on_select(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Box::new(f);
        self
    }

    pub(crate) fn on_fav(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_fav = Box::new(f);
        self
    }
}

impl RenderOnce for GameCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            name,
            img: key,
            fav,
            on_select,
            on_fav,
        } = self;

        div()
            .relative()
            .w(px(CARD_W))
            .rounded_xl()
            .bg(rgb(BG))
            .overflow_hidden()
            .child(
                div()
                    .id(("game", id))
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(BG_HOVER)))
                    .on_click(move |e, w, cx| on_select(e, w, cx))
                    .child(
                        div().w_full().h(px(112.0)).overflow_hidden().child(
                            img(PathBuf::from(format!("public/games/{key}.png")))
                                .w_full()
                                .h(px(112.0))
                                .object_fit(ObjectFit::Cover),
                        ),
                    )
                    .child(
                        div()
                            .h(px(56.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .text_sm()
                                    .text_center()
                                    .line_clamp(2)
                                    .text_ellipsis()
                                    .child(name),
                            ),
                    ),
            )
            .child(
                div()
                    .id(("fav", id))
                    .absolute()
                    .top_2()
                    .right_2()
                    .px_2()
                    .rounded_full()
                    .bg(rgba(0x00000088))
                    .cursor_pointer()
                    .text_color(if fav { rgb(0xfacc15) } else { rgb(0xa1a1aa) })
                    .on_click(move |e, w, cx| on_fav(e, w, cx))
                    .child(if fav { "★" } else { "☆" }),
            )
    }
}
