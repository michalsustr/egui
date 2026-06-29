#![expect(clippy::float_cmp)]
#![expect(clippy::manual_range_contains)]
#![cfg_attr(feature = "document-features", doc = document_features::document_features!())]

pub use egui_core as core;
pub use egui_core::*;

pub mod layout;

pub use egui_core::containers;
pub use egui_core::widgets;
