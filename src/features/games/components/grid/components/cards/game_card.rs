use gpui::{prelude::*, *};
use std::{path::PathBuf, time::Instant};

pub(crate) const CARD_WIDTH: f32 = 150.0;
const IMAGE_HEIGHT: f32 = 112.0;
const ZOOM_HOVER_SCALE: f32 = 1.1;
const ZOOM_HOVER_DURATION_SECS: f32 = 0.35;

const BACKGROUND_COLOR_GAME_CARD: u32 = 0x27272a;
const BACKGROUND_COLOR_GAME_CARD_HOVER: u32 = 0x3f3f46;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

struct HoverZoom {
    is_hovered: bool,
    start_progress: f32,
    started_at: Instant,
}

impl HoverZoom {
    fn new() -> Self {
        Self {
            is_hovered: false,
            start_progress: 0.0,
            started_at: Instant::now(),
        }
    }

    /// Devuelve (progreso actual entre 0 y 1, si la animación sigue en curso).
    fn current_progress(&self, reduce_motion: bool) -> (f32, bool) {
        let target_progress = if self.is_hovered { 1.0 } else { 0.0 };
        if reduce_motion {
            return (target_progress, false);
        }
        let elapsed_ratio =
            (self.started_at.elapsed().as_secs_f32() / ZOOM_HOVER_DURATION_SECS).min(1.0);
        let eased_ratio = elapsed_ratio * elapsed_ratio * (3.0 - 2.0 * elapsed_ratio);
        (
            self.start_progress + (target_progress - self.start_progress) * eased_ratio,
            elapsed_ratio < 1.0 && self.start_progress != target_progress,
        )
    }
}

#[derive(IntoElement)]
pub(crate) struct GameCard {
    card_id: usize,
    name: String,
    img_key: String,
    is_favorite: bool,
    on_select: ClickHandler,
    on_fav: ClickHandler,
}

impl GameCard {
    pub(crate) fn new(card_id: usize, name: String, img_key: String, is_favorite: bool) -> Self {
        Self {
            card_id,
            name,
            img_key,
            is_favorite,
            on_select: Box::new(|_event, _window, _cx| {}),
            on_fav: Box::new(|_event, _window, _cx| {}),
        }
    }

    pub(crate) fn on_select(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Box::new(handler);
        self
    }

    pub(crate) fn on_fav(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_fav = Box::new(handler);
        self
    }
}

impl RenderOnce for GameCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            card_id,
            name,
            img_key,
            is_favorite,
            on_select,
            on_fav,
        } = self;

        let hover_zoom = window.use_keyed_state(("zoom", card_id), cx, |_, _| HoverZoom::new());
        let reduce_motion = cx.reduce_motion();
        let (zoom_progress, is_animating) = hover_zoom.read(cx).current_progress(reduce_motion);
        if is_animating {
            window.request_animation_frame();
        }
        let zoomed_image_height = CARD_WIDTH * (1.0 + (ZOOM_HOVER_SCALE - 1.0) * zoom_progress);

        div()
            .relative()
            .w(px(CARD_WIDTH))
            .rounded_xl()
            .bg(rgb(BACKGROUND_COLOR_GAME_CARD))
            .child(
                div()
                    .id(("game", card_id))
                    .cursor_pointer()
                    .rounded_xl()
                    .hover(|style| style.bg(rgb(BACKGROUND_COLOR_GAME_CARD_HOVER)))
                    .on_hover({
                        let hover_zoom = hover_zoom.clone();
                        move |is_hovered, _window, cx| {
                            hover_zoom.update(cx, |zoom_state, cx| {
                                zoom_state.start_progress = zoom_state.current_progress(false).0;
                                zoom_state.is_hovered = *is_hovered;
                                zoom_state.started_at = Instant::now();
                                cx.notify();
                            })
                        }
                    })
                    .on_click(move |event, window, cx| on_select(event, window, cx))
                    .child(
                        div().w_full().h(px(IMAGE_HEIGHT)).overflow_hidden().child(
                            img(PathBuf::from(format!("public/games/{img_key}.png")))
                                .object_fit(ObjectFit::Cover)
                                .w_full()
                                .h(px(zoomed_image_height))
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
                    .id(("fav", card_id))
                    .absolute()
                    .top_2()
                    .right_2()
                    .px_2()
                    .rounded_full()
                    .bg(rgba(0x00000088))
                    .cursor_pointer()
                    .hover(|style| style.text_color(rgb(0xfacc15)))
                    .text_color(if is_favorite {
                        rgb(0xfacc15)
                    } else {
                        rgb(0xa1a1aa)
                    })
                    .on_click(move |event, window, cx| on_fav(event, window, cx))
                    .child(if is_favorite { "★" } else { "☆" }),
            )
    }
}
