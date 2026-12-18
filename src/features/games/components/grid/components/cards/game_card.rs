use gpui::{prelude::*, *};
use std::{path::PathBuf, time::Instant};

pub(crate) const CARD_W: f32 = 150.0;
const IMAGE_HEIGHT: f32 = 112.0;
const ZOOM_HOVER: f32 = 1.1;
const ZOOM_HOVER_SECS: f32 = 0.35;

const BACKGROUND_COLOR_GAME_CARD: u32 = 0x27272a;
const BACKGROUND_COLOR_GAME_CARD_HOVER: u32 = 0x3f3f46;

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

struct Zoom {
    hovered: bool,
    from: f32,
    since: Instant,
}

impl Zoom {
    fn new() -> Self {
        Self {
            hovered: false,
            from: 0.0,
            since: Instant::now(),
        }
    }

    fn value(&self, reduce_motion: bool) -> (f32, bool) {
        let target = if self.hovered { 1.0 } else { 0.0 };
        if reduce_motion {
            return (target, false);
        }
        let t = (self.since.elapsed().as_secs_f32() / ZOOM_HOVER_SECS).min(1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        (
            self.from + (target - self.from) * eased,
            t < 1.0 && self.from != target,
        )
    }
}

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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            name,
            img: key,
            fav,
            on_select,
            on_fav,
        } = self;

        let zoom = window.use_keyed_state(("zoom", id), cx, |_, _| Zoom::new());
        let reduce_motion = cx.reduce_motion();
        let (z, animating) = zoom.read(cx).value(reduce_motion);
        if animating {
            window.request_animation_frame();
        }
        let img_h = CARD_W * (1.0 + (ZOOM_HOVER - 1.0) * z);

        div()
            .relative()
            .w(px(CARD_W))
            .rounded_xl()
            .bg(rgb(BACKGROUND_COLOR_GAME_CARD))
            .child(
                div()
                    .id(("game", id))
                    .cursor_pointer()
                    .rounded_xl()
                    .hover(|d| d.bg(rgb(BACKGROUND_COLOR_GAME_CARD_HOVER)))
                    .on_hover({
                        let zoom = zoom.clone();
                        move |hovered, _, cx| {
                            zoom.update(cx, |s, cx| {
                                s.from = s.value(false).0;
                                s.hovered = *hovered;
                                s.since = Instant::now();
                                cx.notify();
                            })
                        }
                    })
                    .on_click(move |e, w, cx| on_select(e, w, cx))
                    .child(
                        div().w_full().h(px(IMAGE_HEIGHT)).overflow_hidden().child(
                            img(PathBuf::from(format!("public/games/{key}.png")))
                                .object_fit(ObjectFit::Cover)
                                .w_full()
                                .h(px(img_h))
                                .flex_none()
                                .rounded_t_xl(),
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
