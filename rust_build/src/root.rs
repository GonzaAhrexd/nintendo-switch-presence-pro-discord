use gpui::{prelude::*, *};

pub struct Root {
    tab: usize,
}

impl Root {
    pub fn new() -> Self {
        Self { tab: 0 }
    }
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = ["All Games", "Favorites", "Settings"];

        let nav = div()
            .flex()
            .justify_center()
            .gap_2()
            .p_2()
            .bg(rgb(0x7f1d1d))
            .children(labels.iter().enumerate().map(|(i, l)| {
                div()
                    .id(("tab", i))
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xe4e4e7))
                    .when(self.tab == i, |d| d.bg(rgb(0x991b1b)))
                    .hover(|d| d.bg(rgb(0x991b1b)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab = i;
                        cx.notify();
                    }))
                    .child(*l)
            }));

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x030712))
            .text_color(rgb(0xffffff))
            .child(nav)
            .child(div().flex_1().p_6().child(format!("Tab activa: {}", labels[self.tab])))
    }
}