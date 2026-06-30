//! Widget substrate abstractions for egui-core.

use crate::{Response, Ui};

#[path = "../../../egui-components/src/widgets/button.rs"]
mod button;
#[path = "../../../egui-components/src/widgets/checkbox.rs"]
mod checkbox;
#[path = "../../../egui-components/src/widgets/color_picker.rs"]
pub mod color_picker;
#[path = "../../../egui-components/src/widgets/drag_value.rs"]
pub(crate) mod drag_value;
#[path = "../../../egui-components/src/widgets/hyperlink.rs"]
mod hyperlink;
mod image;
#[path = "../../../egui-components/src/widgets/label.rs"]
mod label;
#[path = "../../../egui-components/src/widgets/progress_bar.rs"]
mod progress_bar;
#[path = "../../../egui-components/src/widgets/radio_button.rs"]
mod radio_button;
#[path = "../../../egui-components/src/widgets/separator.rs"]
mod separator;
#[path = "../../../egui-components/src/widgets/slider.rs"]
mod slider;
#[path = "../../../egui-components/src/widgets/spinner.rs"]
mod spinner;
#[path = "../../../egui-components/src/widgets/text_edit/mod.rs"]
pub mod text_edit;

pub use self::{
    button::Button,
    checkbox::Checkbox,
    drag_value::DragValue,
    hyperlink::{Hyperlink, Link},
    image::{
        FrameDurations, Image, ImageFit, ImageOptions, ImageSize, ImageSource, decode_animated_image_uri,
        has_gif_magic_header, has_webp_header, paint_texture_at,
    },
    label::Label,
    progress_bar::ProgressBar,
    radio_button::RadioButton,
    separator::Separator,
    slider::{Slider, SliderClamping, SliderOrientation},
    spinner::Spinner,
    text_edit::{TextBuffer, TextEdit},
};

/// Anything implementing Widget can be added to a [`Ui`] with [`Ui::add`].
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub trait Widget {
    /// Allocate space, interact, paint, and return a [`Response`].
    fn ui(self, ui: &mut Ui) -> Response;
}

impl<F> Widget for F
where
    F: FnOnce(&mut Ui) -> Response,
{
    fn ui(self, ui: &mut Ui) -> Response {
        self(ui)
    }
}

/// Marker trait for widgets that expose state in memory.
pub trait WidgetWithState {
    type State;
}

/// Show a button to reset a value to its default.
pub fn reset_button<T: Default + PartialEq>(ui: &mut Ui, value: &mut T, text: &str) {
    reset_button_with(ui, value, text, T::default());
}

/// Show a button to reset a value to its default.
pub fn reset_button_with<T: PartialEq>(ui: &mut Ui, value: &mut T, text: &str, reset_value: T) {
    if ui
        .add_enabled(*value != reset_value, Button::new(text))
        .clicked()
    {
        *value = reset_value;
    }
}

/// Show a small button to switch to/from dark/light mode (globally).
pub fn global_theme_preference_switch(ui: &mut Ui) {
    if let Some(new_theme) = ui.ctx().theme().small_toggle_button(ui) {
        ui.ctx().set_theme(new_theme);
    }
}

/// Show larger buttons for switching between light and dark mode (globally).
pub fn global_theme_preference_buttons(ui: &mut Ui) {
    let mut theme_preference = ui.options(|opt| opt.theme_preference);
    theme_preference.radio_buttons(ui);
    ui.ctx().set_theme(theme_preference);
}
