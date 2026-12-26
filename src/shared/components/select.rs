//! Select con buscador, reutilizable y estilable desde afuera.
//!
//! La caja cerrada (el "trigger") se estila como cualquier `div`. El menú
//! desplegable usa los colores de las constantes de abajo.

use gpui::{prelude::*, *};

use super::input::{Input, InputState};

const PANEL_BG: u32 = 0x18181b;
const PANEL_BORDER: u32 = 0x3f3f46;
const SEARCH_BG: u32 = 0x27272a;
const ITEM_HOVER: u32 = 0x27272a;
const ITEM_SELECTED: u32 = 0x3f3f46;
const LIST_MAX_HEIGHT: f32 = 260.0;

/// Estado del select (opciones, selección y buscador). Vive en una `Entity`.
pub struct SelectState {
    options: Vec<SharedString>,
    selected: usize,
    open: bool,
    search: Entity<InputState>,
    trigger_bounds: Bounds<Pixels>,
}

impl SelectState {
    pub fn new(
        options: Vec<SharedString>,
        search_placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(search_placeholder, cx));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Self {
            options,
            selected: 0,
            open: false,
            search,
            trigger_bounds: Bounds::default(),
        }
    }

    /// Posición de la opción elegida (0 es la primera).
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// Texto de la opción elegida.
    pub fn selected(&self) -> &str {
        self.options.get(self.selected).map_or("", |option| option)
    }

    /// Posiciones de las opciones que coinciden con lo escrito en el buscador.
    fn matches(&self, cx: &App) -> Vec<usize> {
        let query = self.search.read(cx).value().to_lowercase();
        self.options
            .iter()
            .enumerate()
            .filter(|(_, option)| query.is_empty() || option.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    }

    fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.close(window, cx);
        } else {
            self.open = true;
            self.search
                .update(cx, |search, cx| search.focus(window, cx));
            cx.notify();
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.search
            .update(cx, |search, cx| search.clear(window, cx));
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = index;
        self.close(window, cx);
    }

    /// Un click afuera cierra el menú, salvo que sea sobre el propio trigger
    /// (ese lo maneja `toggle`).
    fn on_mouse_down_out(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.trigger_bounds.contains(&event.position) {
            self.close(window, cx);
        }
    }

    /// Escape cierra; Enter elige la primera coincidencia.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => self.close(window, cx),
            "enter" => {
                if let Some(&first) = self.matches(cx).first() {
                    self.choose(first, window, cx);
                }
            }
            _ => {}
        }
    }
}

/// El componente que usás en tus vistas. Se estila igual que un `div`:
/// `Select::new(&state).w_full().h(px(40.)).px_3().rounded_lg().bg(...)`.
#[derive(IntoElement)]
pub struct Select {
    state: Entity<SelectState>,
    base: Div,
}

impl Select {
    pub fn new(state: &Entity<SelectState>) -> Self {
        Self {
            state: state.clone(),
            // Estilos por defecto: lo que encadenes después los pisa.
            base: div()
                .relative()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .cursor_pointer(),
        }
    }
}

impl Styled for Select {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let id = state.entity_id().as_u64() as usize;

        let select = state.read(cx);
        let open = select.open;
        let selected = select.selected;
        let trigger_bounds = select.trigger_bounds;
        let label = SharedString::from(select.selected().to_string());
        let search = select.search.clone();
        let options = select.options.clone();
        let matches = select.matches(cx);

        let record_bounds = state.clone();
        let trigger = self
            .base
            .id(("select", id))
            .on_click(
                window.listener_for(&state, |select, _: &ClickEvent, window, cx| {
                    select.toggle(window, cx)
                }),
            )
            .child(div().flex_1().truncate().child(label))
            .child(div().text_xs().child(if open { "▲" } else { "▼" }))
            // Mide el trigger para ubicar y dimensionar el menú.
            .child(
                canvas(
                    move |bounds, _, cx| {
                        record_bounds.update(cx, |select, _| select.trigger_bounds = bounds)
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );

        trigger.when(open, |trigger| {
            let items = matches.iter().map(|&index| {
                div()
                    .id(("select-option", index))
                    .px_3()
                    .py_2()
                    .text_sm()
                    .cursor_pointer()
                    .when(index == selected, |item| {
                        item.bg(rgb(ITEM_SELECTED)).font_weight(FontWeight::BOLD)
                    })
                    .hover(|item| item.bg(rgb(ITEM_HOVER)))
                    .on_click(
                        window.listener_for(&state, move |select, _: &ClickEvent, window, cx| {
                            select.choose(index, window, cx)
                        }),
                    )
                    .child(options[index].clone())
            });

            let list = div()
                .id(("select-list", id))
                .flex()
                .flex_col()
                .max_h(px(LIST_MAX_HEIGHT))
                .overflow_y_scroll()
                .children(items)
                .when(matches.is_empty(), |list| {
                    list.child(div().px_3().py_2().text_sm().child("No results"))
                });

            let panel = div()
                .w(trigger_bounds.size.width)
                .flex()
                .flex_col()
                .gap_2()
                .p_2()
                .rounded_lg()
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(PANEL_BORDER))
                .shadow_lg()
                .occlude()
                .on_mouse_down_out(window.listener_for(&state, SelectState::on_mouse_down_out))
                .on_key_down(window.listener_for(&state, SelectState::on_key_down))
                .child(
                    Input::new(&search)
                        .w_full()
                        .h(px(36.0))
                        .px_3()
                        .rounded_md()
                        .bg(rgb(SEARCH_BG))
                        .text_sm(),
                )
                .child(list);

            trigger.child(
                deferred(
                    anchored()
                        .position(point(
                            trigger_bounds.left(),
                            trigger_bounds.bottom() + px(4.0),
                        ))
                        .anchor(Anchor::TopLeft)
                        .snap_to_window_with_margin(px(8.0))
                        .child(panel),
                )
                .priority(1),
            )
        })
    }
}
