//! Compatibility facade over `egui-core` and `egui-components`.

pub use egui_components::*;
pub use egui_components as components;
pub use egui_core as core;

/// Facade extension methods for `Context` debug and inspection helpers.
pub trait ContextUiExt {
    /// Shows the contents of `Context::memory`.
    fn memory_ui(&self, ui: &mut Ui);

    /// Show the state of egui, including input and output.
    fn inspection_ui(&self, ui: &mut Ui);

    /// Edit the `Style` for a specific `Theme`.
    fn style_ui(&self, ui: &mut Ui, theme: Theme);
}

impl ContextUiExt for Context {
    fn memory_ui(&self, ui: &mut Ui) {
        Context::memory_ui(self, ui);
    }

    fn inspection_ui(&self, ui: &mut Ui) {
        Context::inspection_ui(self, ui);
    }

    fn style_ui(&self, ui: &mut Ui, theme: Theme) {
        Context::style_ui(self, ui, theme);
    }
}

/// Facade extension methods for theme convenience widgets.
pub trait ThemeUiExt {
    /// Show a small toggle button for light and dark mode.
    #[must_use]
    fn small_toggle_button(self, ui: &mut Ui) -> Option<Self>
    where
        Self: Sized;
}

impl ThemeUiExt for Theme {
    fn small_toggle_button(self, ui: &mut Ui) -> Option<Self> {
        if self == Self::Dark {
            if ui
                .add(Button::new("☀").frame(false))
                .on_hover_text("Switch to light mode")
                .clicked()
            {
                return Some(Self::Light);
            }
        } else if ui
            .add(Button::new("🌙").frame(false))
            .on_hover_text("Switch to dark mode")
            .clicked()
        {
            return Some(Self::Dark);
        }

        None
    }
}

/// Facade-owned extension trait path for `Response` popup helpers.
pub mod response_popup {
    use crate::{InnerResponse, Response, Ui};

    /// Popup helper methods for [`Response`].
    pub trait ResponsePopupExt {
        fn context_menu(&self, add_contents: impl FnOnce(&mut Ui)) -> Option<InnerResponse<()>>;
        fn context_menu_opened(&self) -> bool;
    }

    impl ResponsePopupExt for Response {
        fn context_menu(&self, add_contents: impl FnOnce(&mut Ui)) -> Option<InnerResponse<()>> {
            egui_components::ResponsePopupExt::context_menu(self, add_contents)
        }

        fn context_menu_opened(&self) -> bool {
            egui_components::ResponsePopupExt::context_menu_opened(self)
        }
    }
}

pub mod prelude {
    pub use crate::components::prelude::*;
    pub use crate::{ContextUiExt, ThemeUiExt};
    pub use crate::response_popup::ResponsePopupExt;
}
