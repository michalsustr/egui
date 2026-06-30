//! Default widgets, containers, and layout components for egui.

pub use egui_core::*;
mod ui_extensions;

pub use ui_extensions::{
    ResponsePopupExt, UiColorExt, UiContainersExt, UiMenuExt, UiTextExt, UiWidgetsExt,
};

pub mod prelude {
    pub use crate::{
        ResponsePopupExt, UiColorExt, UiContainersExt, UiMenuExt, UiTextExt, UiWidgetsExt,
    };
}
