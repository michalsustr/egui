//! `egui`: an easy-to-use GUI in pure Rust.
#![cfg_attr(feature = "document-features", doc = document_features::document_features!())]

pub use egui_core as core;
pub use egui_components as components;
pub use egui_core::*;
pub use egui_components::*;

/// Convenience imports for batteries-included `egui` usage.
pub mod prelude {
    pub use crate::components::prelude::*;
}

/// A small set of emoji/icon string constants used by demos and examples.
pub mod special_emojis {
    pub const GITHUB: &str = "🐙";
    pub const OS_APPLE: &str = "";
    pub const OS_LINUX: &str = "🐧";
    pub const OS_WINDOWS: &str = "⊞";
}

/// Helper function that adds a label when compiling with debug assertions enabled.
pub fn warn_if_debug_build(ui: &mut crate::Ui) {
    if cfg!(debug_assertions) {
        ui.label(
            RichText::new("⚠ Debug build ⚠")
                .small()
                .color(ui.visuals().warn_fg_color),
        )
        .on_hover_text("egui was compiled with debug assertions enabled.");
    }
}

/// Include an image in the binary.
///
/// This is a wrapper over `include_bytes!`, and behaves in the same way.
#[macro_export]
macro_rules! include_image {
    ($path:expr $(,)?) => {
        $crate::ImageSource::Bytes {
            uri: ::std::borrow::Cow::Borrowed(concat!("bytes://", $path)),
            bytes: $crate::load::Bytes::Static(include_bytes!($path)),
        }
    };
}

/// Create a [`Hyperlink`] to the current [`file!()`] (and line) on Github.
#[macro_export]
macro_rules! github_link_file_line {
    ($github_url: expr, $label: expr) => {{
        let url = format!("{}{}#L{}", $github_url, file!(), line!());
        $crate::Hyperlink::from_label_and_url($label, url)
    }};
}

/// Create a [`Hyperlink`] to the current [`file!()`] on github.
#[macro_export]
macro_rules! github_link_file {
    ($github_url: expr, $label: expr) => {{
        let url = format!("{}{}", $github_url, file!());
        $crate::Hyperlink::from_label_and_url($label, url)
    }};
}
