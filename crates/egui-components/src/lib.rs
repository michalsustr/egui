#![expect(clippy::float_cmp)]
#![expect(clippy::manual_range_contains)]
#![cfg_attr(feature = "document-features", doc = document_features::document_features!())]

pub use egui_core as core;
pub use egui_core::*;

mod ui_extensions;
pub use self::ui_extensions::*;

pub mod prelude {
    pub use crate::{UiColorExt, UiContainersExt, UiMenuExt, UiTextExt, UiWidgetsExt};
}
