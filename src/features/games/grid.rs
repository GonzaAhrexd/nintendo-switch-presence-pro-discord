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
      .gap_4()
      .overflow_y_scroll()
      .children(
        list
          .into_iter()
          .enumerate()
          .map(|(i, g)| {
            let (name, key) = (g.name.clone(), g.img.clone());
            div()
              .id(("game", i))
              .w(px(160.0))
              .rounded_xl()
              .bg(rgb(0x27272a))
              .overflow_hidden()
              .cursor_pointer()
              .hover(|d| d.bg(rgb(0x3f3f46)))
              .on_click(cx.listener(move |this, _, _, _| this.select(&name, &key)))
              .child(
                img(PathBuf::from(format!("public/games/{}.png", g.img)))
                  .w_full()
                  .h(px(120.0))
                  .object_fit(ObjectFit::Cover)
              )
              .child(div().p_3().text_center().child(g.name.clone()))
          })
      )
  }
}
