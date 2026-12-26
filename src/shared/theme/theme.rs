use gpui::{Global, Rgba, rgb, rgba};

#[derive(Clone, Copy)]
pub struct Theme {
    /// Fondo de la app.
    pub page: Rgba,
    /// Texto principal.
    pub text: Rgba,
    /// Tarjetas, buscador, select y botones.
    pub surface: Rgba,
    pub surface_hover: Rgba,
    pub border: Rgba,
    /// Fondo del menú desplegable del select.
    pub panel: Rgba,
    /// Barra de pestañas y la pestaña activa.
    pub nav: Rgba,
    pub nav_active: Rgba,
    /// Borde de lo seleccionado (la consola elegida).
    pub accent: Rgba,
    /// Fondo del círculo de la estrella de favorito.
    pub star_bg: Rgba,
}

impl Global for Theme {}

impl Theme {
    pub fn new(dark_mode: bool) -> Self {
        if dark_mode {
            Self::dark()
        } else {
            Self::light()
        }
    }

    fn dark() -> Self {
        Self {
            page: rgb(0x030712),
            text: rgb(0xffffff),
            surface: rgb(0x27272a),
            surface_hover: rgb(0x3f3f46),
            border: rgb(0x3f3f46),
            panel: rgb(0x18181b),
            nav: rgb(0x7f1d1d),
            nav_active: rgb(0x991b1b),
            accent: rgb(0xdc2626),
            star_bg: rgba(0x00000088),
        }
    }

    fn light() -> Self {
        Self {
            page: rgb(0xffffff),
            text: rgb(0x18181b),
            surface: rgb(0xf4f4f5),
            surface_hover: rgb(0xe4e4e7),
            border: rgb(0xd4d4d8),
            panel: rgb(0xffffff),
            nav: rgb(0xdc2626),
            nav_active: rgb(0xb91c1c),
            accent: rgb(0xdc2626),
            star_bg: rgba(0xffffffcc),
        }
    }
}
