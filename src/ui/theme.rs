use gpui::{Pixels, Rgba, Window, WindowAppearance, px, rgb, rgba};

/// Colors and hairline width, resolved from the system light/dark setting on every render.
#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Rgba,
    pub surface: Rgba,
    pub border: Rgba,
    pub border_strong: Rgba,
    pub text: Rgba,
    pub text_2: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub on_accent: Rgba,
    pub accent_bg: Rgba,
    pub accent_text: Rgba,
    pub success: Rgba,
    pub danger: Rgba,
    pub hair: Pixels,
}

impl Theme {
    pub fn new(window: &Window) -> Self {
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        // One device pixel, like a browser's 0.5px border on a retina screen.
        let hair = px(1.0 / window.scale_factor().max(1.0));

        if dark {
            Self {
                bg: rgb(0x262624),
                surface: rgb(0x30302e),
                border: rgba(0xffffff1f),
                border_strong: rgba(0xffffff33),
                text: rgb(0xf5f4ef),
                text_2: rgb(0xb5b3aa),
                muted: rgb(0x7f7d76),
                accent: rgb(0x378add),
                accent_hover: rgb(0x4a96e3),
                on_accent: rgb(0xffffff),
                accent_bg: rgb(0x0c447c),
                accent_text: rgb(0xb5d4f4),
                success: rgb(0x97c459),
                danger: rgb(0xf09595),
                hair,
            }
        } else {
            Self {
                bg: rgb(0xffffff),
                surface: rgb(0xf5f4ef),
                border: rgba(0x00000026),
                border_strong: rgba(0x0000003d),
                text: rgb(0x1f1e1d),
                text_2: rgb(0x6b6a65),
                muted: rgb(0xa09f98),
                accent: rgb(0x2f6fd6),
                accent_hover: rgb(0x2760bd),
                on_accent: rgb(0xffffff),
                accent_bg: rgb(0xe6f1fb),
                accent_text: rgb(0x185fa5),
                success: rgb(0x3b6d11),
                danger: rgb(0xa32d2d),
                hair,
            }
        }
    }
}
