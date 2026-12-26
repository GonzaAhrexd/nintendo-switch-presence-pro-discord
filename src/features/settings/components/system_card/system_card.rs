use crate::shared::theme::theme::Theme;
use gpui::{prelude::*, *};
use std::path::PathBuf;

const BG: u32 = 0x27272a;
const BG_HOVER: u32 = 0x3f3f46;
const BORDER: u32 = 0x3f3f46;
const BORDER_SELECTED: u32 = 0xdc2626;
const IMAGE_HEIGHT: f32 = 160.0;

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Tarjeta para elegir una consola: imagen arriba y nombre abajo.
#[derive(IntoElement)]
pub(crate) struct SystemCard {
    id: usize,
    title: &'static str,
    image: &'static str,
    selected: bool,
    on_select: Handler,
}

impl SystemCard {
    pub(crate) fn new(id: usize, title: &'static str, image: &'static str, selected: bool) -> Self {
        Self {
            id,
            title,
            image,
            selected,
            on_select: Box::new(|_, _, _| {}),
        }
    }

    pub(crate) fn on_select(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Box::new(handler);
        self
    }
}

impl RenderOnce for SystemCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            image,
            selected,
            on_select,
        } = self;

        let theme = *cx.global::<Theme>();

        div()
            .id(("system", id))
            .flex_1()
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded_xl()
            .bg(theme.surface)
            .border_2()
            .border_color(rgb(if selected { BORDER_SELECTED } else { BORDER }))
            .cursor_pointer()
            .hover(|card| card.bg(theme.surface_hover))
            .on_click(move |event, window, cx| on_select(event, window, cx))
            .child(
                img(PathBuf::from(format!("public/systems/{image}.png")))
                    .object_fit(ObjectFit::Contain)
                    .w_full()
                    .h(px(IMAGE_HEIGHT))
                    .rounded_lg(),
            )
            .child(
                div()
                    .text_center()
                    .when(selected, |label| label.font_weight(FontWeight::BOLD))
                    .child(title),
            )
    }
}
