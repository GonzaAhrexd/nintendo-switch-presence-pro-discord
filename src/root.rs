use crate::features::games::{self, Game};
use crate::features::presence::Presence;
use crate::shared::components::input::InputState;
use crate::shared::components::select::SelectState;
use crate::shared::store::{Store, System};
use gpui::{prelude::*, *};
use std::collections::BTreeSet;

pub struct Root {
    pub(crate) tab: usize,
    pub(crate) games: Vec<Game>,
    pub(crate) presence: Option<Presence>,
    pub(crate) store: Store,
    pub(crate) search_input: Entity<InputState>,
    pub(crate) sort_asc: bool,
    pub(crate) franchise_select: Entity<SelectState>,
}

impl Root {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let store = Store::load();
        let mut presence = Presence::connect_home(store.system);
        if let Some(p) = &mut presence {
            let _ = p.set(
                "Home",
                "Idle",
                match store.system {
                    System::Switch1 => "switch1",
                    System::Switch2 => "switch2",
                },
            );
        }

        let search_input = cx.new(|cx| InputState::new("Search game...", cx));
        cx.observe(&search_input, |_, _, cx| cx.notify()).detach();

        let games = games::load();

        let franchises: BTreeSet<&str> = games.iter().map(|game| game.franchise.as_str()).collect();
        let options: Vec<SharedString> = std::iter::once("All")
            .chain(franchises)
            .map(|name| SharedString::from(name.to_string()))
            .collect();

        let franchise_select = cx.new(|cx| SelectState::new(options, "Search franchise...", cx));
        cx.observe(&franchise_select, |_, _, cx| cx.notify())
            .detach();

        Self {
            tab: 0,
            games: games,
            presence,
            store: Store::load(),
            search_input,
            franchise_select,
            sort_asc: true,
        }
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

        let body = match self.tab {
            0 => self
                .grid("All Games", self.games.iter().collect(), cx)
                .into_any_element(),
            1 => self
                .grid(
                    "Favorites",
                    self.games
                        .iter()
                        .filter(|g| self.store.favorites.contains(&g.name))
                        .collect(),
                    cx,
                )
                .into_any_element(),
            2 => self.settings(cx).into_any_element(),
            _ => div()
                .p_6()
                .child(format!("Tab activa: {}", labels[self.tab]))
                .into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x030712))
            .text_color(rgb(0xffffff))
            .child(nav)
            .child(div().flex_1().overflow_hidden().child(body))
    }
}
