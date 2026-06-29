use crate::containers::menu;
use crate::ecolor::Hsva;
use crate::widgets::{color_picker, *};
use crate::*;

/// `Ui` text-focused convenience methods.
pub trait UiTextExt {
    /// Show some text.
    fn label(&mut self, text: impl Into<WidgetText>) -> Response;

    /// Show colored text.
    fn colored_label(&mut self, color: impl Into<Color32>, text: impl Into<RichText>) -> Response;

    /// Show large text.
    fn heading(&mut self, text: impl Into<RichText>) -> Response;

    /// Show monospace (fixed width) text.
    fn monospace(&mut self, text: impl Into<RichText>) -> Response;

    /// Show text as monospace with a gray background.
    fn code(&mut self, text: impl Into<RichText>) -> Response;

    /// Show small text.
    fn small(&mut self, text: impl Into<RichText>) -> Response;

    /// Show text that stands out a bit.
    fn strong(&mut self, text: impl Into<RichText>) -> Response;

    /// Show text that is weaker.
    fn weak(&mut self, text: impl Into<RichText>) -> Response;

    /// Looks like a hyperlink.
    fn link(&mut self, text: impl Into<WidgetText>) -> Response;

    /// Link to a web page.
    fn hyperlink(&mut self, url: impl ToString) -> Response;

    /// Link with custom label and URL.
    fn hyperlink_to(&mut self, label: impl Into<WidgetText>, url: impl ToString) -> Response;

    /// Single-line text editor.
    fn text_edit_singleline<S: text_edit::TextBuffer>(&mut self, text: &mut S) -> Response;

    /// Multiline text editor.
    fn text_edit_multiline<S: text_edit::TextBuffer>(&mut self, text: &mut S) -> Response;

    /// Code-oriented text editor.
    fn code_editor<S: text_edit::TextBuffer>(&mut self, text: &mut S) -> Response;
}

impl UiTextExt for Ui {
    #[inline]
    fn label(&mut self, text: impl Into<WidgetText>) -> Response {
        Label::new(text).ui(self)
    }

    fn colored_label(&mut self, color: impl Into<Color32>, text: impl Into<RichText>) -> Response {
        Label::new(text.into().color(color)).ui(self)
    }

    fn heading(&mut self, text: impl Into<RichText>) -> Response {
        Label::new(text.into().heading()).ui(self)
    }

    fn monospace(&mut self, text: impl Into<RichText>) -> Response {
        Label::new(text.into().monospace()).ui(self)
    }

    fn code(&mut self, text: impl Into<RichText>) -> Response {
        Label::new(text.into().code()).ui(self)
    }

    fn small(&mut self, text: impl Into<RichText>) -> Response {
        Label::new(text.into().small()).ui(self)
    }

    fn strong(&mut self, text: impl Into<RichText>) -> Response {
        Label::new(text.into().strong()).ui(self)
    }

    fn weak(&mut self, text: impl Into<RichText>) -> Response {
        Label::new(text.into().weak()).ui(self)
    }

    fn link(&mut self, text: impl Into<WidgetText>) -> Response {
        Link::new(text).ui(self)
    }

    fn hyperlink(&mut self, url: impl ToString) -> Response {
        Hyperlink::new(url).ui(self)
    }

    fn hyperlink_to(&mut self, label: impl Into<WidgetText>, url: impl ToString) -> Response {
        Hyperlink::from_label_and_url(label, url).ui(self)
    }

    fn text_edit_singleline<S: text_edit::TextBuffer>(&mut self, text: &mut S) -> Response {
        TextEdit::singleline(text).ui(self)
    }

    fn text_edit_multiline<S: text_edit::TextBuffer>(&mut self, text: &mut S) -> Response {
        TextEdit::multiline(text).ui(self)
    }

    fn code_editor<S: text_edit::TextBuffer>(&mut self, text: &mut S) -> Response {
        self.add(TextEdit::multiline(text).code_editor())
    }
}

/// `Ui` widget-construction convenience methods.
pub trait UiWidgetsExt {
    fn button<'a>(&mut self, atoms: impl IntoAtoms<'a>) -> Response;
    fn small_button<'a>(&mut self, atoms: impl IntoAtoms<'a>) -> Response;
    fn checkbox<'a>(&mut self, checked: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Response;
    fn toggle_value<'a>(&mut self, selected: &mut bool, atoms: impl IntoAtoms<'a>) -> Response;
    fn radio<'a>(&mut self, selected: bool, atoms: impl IntoAtoms<'a>) -> Response;
    fn radio_value<'a, Value: PartialEq>(
        &mut self,
        current_value: &mut Value,
        alternative: Value,
        atoms: impl IntoAtoms<'a>,
    ) -> Response;
    fn selectable_label<'a>(&mut self, checked: bool, text: impl IntoAtoms<'a>) -> Response;
    fn selectable_value<'a, Value: PartialEq>(
        &mut self,
        current_value: &mut Value,
        selected_value: Value,
        text: impl IntoAtoms<'a>,
    ) -> Response;
    fn separator(&mut self) -> Response;
    fn spinner(&mut self) -> Response;
    fn drag_angle(&mut self, radians: &mut f32) -> Response;
    fn drag_angle_tau(&mut self, radians: &mut f32) -> Response;
    fn image<'a>(&mut self, source: impl Into<ImageSource<'a>>) -> Response;
}

impl UiWidgetsExt for Ui {
    #[inline]
    fn button<'a>(&mut self, atoms: impl IntoAtoms<'a>) -> Response {
        Button::new(atoms).ui(self)
    }

    fn small_button<'a>(&mut self, atoms: impl IntoAtoms<'a>) -> Response {
        Button::new(atoms).small().ui(self)
    }

    #[inline]
    fn checkbox<'a>(&mut self, checked: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Response {
        Checkbox::new(checked, atoms).ui(self)
    }

    fn toggle_value<'a>(&mut self, selected: &mut bool, atoms: impl IntoAtoms<'a>) -> Response {
        let mut response = <Self as UiWidgetsExt>::selectable_label(self, *selected, atoms);
        if response.clicked() {
            *selected = !*selected;
            response.mark_changed();
        }
        response
    }

    #[inline]
    fn radio<'a>(&mut self, selected: bool, atoms: impl IntoAtoms<'a>) -> Response {
        RadioButton::new(selected, atoms).ui(self)
    }

    fn radio_value<'a, Value: PartialEq>(
        &mut self,
        current_value: &mut Value,
        alternative: Value,
        atoms: impl IntoAtoms<'a>,
    ) -> Response {
        let mut response = <Self as UiWidgetsExt>::radio(self, *current_value == alternative, atoms);
        if response.clicked() && *current_value != alternative {
            *current_value = alternative;
            response.mark_changed();
        }
        response
    }

    fn selectable_label<'a>(&mut self, checked: bool, text: impl IntoAtoms<'a>) -> Response {
        Button::selectable(checked, text).ui(self)
    }

    fn selectable_value<'a, Value: PartialEq>(
        &mut self,
        current_value: &mut Value,
        selected_value: Value,
        text: impl IntoAtoms<'a>,
    ) -> Response {
        let mut response =
            <Self as UiWidgetsExt>::selectable_label(self, *current_value == selected_value, text);
        if response.clicked() && *current_value != selected_value {
            *current_value = selected_value;
            response.mark_changed();
        }
        response
    }

    #[inline]
    fn separator(&mut self) -> Response {
        Separator::default().ui(self)
    }

    #[inline]
    fn spinner(&mut self) -> Response {
        Spinner::new().ui(self)
    }

    fn drag_angle(&mut self, radians: &mut f32) -> Response {
        let mut degrees = radians.to_degrees();
        let mut response = self.add(DragValue::new(&mut degrees).speed(1.0).suffix("°"));

        if degrees != radians.to_degrees() {
            *radians = degrees.to_radians();
            response.mark_changed();
        }

        response
    }

    fn drag_angle_tau(&mut self, radians: &mut f32) -> Response {
        use std::f32::consts::TAU;

        let mut taus = *radians / TAU;
        let mut response = self.add(DragValue::new(&mut taus).speed(0.01).suffix("τ"));

        if self.style().explanation_tooltips {
            response =
                response.on_hover_text("1τ = one turn, 0.5τ = half a turn, etc. 0.25τ = 90°");
        }

        if taus != *radians / TAU {
            *radians = taus * TAU;
            response.mark_changed();
        }

        response
    }

    #[inline]
    fn image<'a>(&mut self, source: impl Into<ImageSource<'a>>) -> Response {
        Image::new(source).ui(self)
    }
}

/// `Ui` color-edit convenience methods.
pub trait UiColorExt {
    fn color_edit_button_srgba(&mut self, srgba: &mut Color32) -> Response;
    fn color_edit_button_hsva(&mut self, hsva: &mut Hsva) -> Response;
    fn color_edit_button_srgb(&mut self, srgb: &mut [u8; 3]) -> Response;
    fn color_edit_button_rgb(&mut self, rgb: &mut [f32; 3]) -> Response;
    fn color_edit_button_srgba_premultiplied(&mut self, srgba: &mut [u8; 4]) -> Response;
    fn color_edit_button_srgba_unmultiplied(&mut self, srgba: &mut [u8; 4]) -> Response;
    fn color_edit_button_rgba_premultiplied(&mut self, rgba_premul: &mut [f32; 4]) -> Response;
    fn color_edit_button_rgba_unmultiplied(&mut self, rgba_unmul: &mut [f32; 4]) -> Response;
}

impl UiColorExt for Ui {
    fn color_edit_button_srgba(&mut self, srgba: &mut Color32) -> Response {
        color_picker::color_edit_button_srgba(self, srgba, color_picker::Alpha::BlendOrAdditive)
    }

    fn color_edit_button_hsva(&mut self, hsva: &mut Hsva) -> Response {
        color_picker::color_edit_button_hsva(self, hsva, color_picker::Alpha::BlendOrAdditive)
    }

    fn color_edit_button_srgb(&mut self, srgb: &mut [u8; 3]) -> Response {
        color_picker::color_edit_button_srgb(self, srgb)
    }

    fn color_edit_button_rgb(&mut self, rgb: &mut [f32; 3]) -> Response {
        color_picker::color_edit_button_rgb(self, rgb)
    }

    fn color_edit_button_srgba_premultiplied(&mut self, srgba: &mut [u8; 4]) -> Response {
        let mut color = Color32::from_rgba_premultiplied(srgba[0], srgba[1], srgba[2], srgba[3]);
        let response = <Self as UiColorExt>::color_edit_button_srgba(self, &mut color);
        *srgba = color.to_array();
        response
    }

    fn color_edit_button_srgba_unmultiplied(&mut self, srgba: &mut [u8; 4]) -> Response {
        let mut rgba = Rgba::from_srgba_unmultiplied(srgba[0], srgba[1], srgba[2], srgba[3]);
        let response =
            color_picker::color_edit_button_rgba(self, &mut rgba, color_picker::Alpha::OnlyBlend);
        *srgba = rgba.to_srgba_unmultiplied();
        response
    }

    fn color_edit_button_rgba_premultiplied(&mut self, rgba_premul: &mut [f32; 4]) -> Response {
        let mut rgba = Rgba::from_rgba_premultiplied(
            rgba_premul[0],
            rgba_premul[1],
            rgba_premul[2],
            rgba_premul[3],
        );
        let response = color_picker::color_edit_button_rgba(
            self,
            &mut rgba,
            color_picker::Alpha::BlendOrAdditive,
        );
        *rgba_premul = rgba.to_array();
        response
    }

    fn color_edit_button_rgba_unmultiplied(&mut self, rgba_unmul: &mut [f32; 4]) -> Response {
        let mut rgba = Rgba::from_rgba_unmultiplied(
            rgba_unmul[0],
            rgba_unmul[1],
            rgba_unmul[2],
            rgba_unmul[3],
        );
        let response =
            color_picker::color_edit_button_rgba(self, &mut rgba, color_picker::Alpha::OnlyBlend);
        *rgba_unmul = rgba.to_rgba_unmultiplied();
        response
    }
}

/// `Ui` container convenience methods.
pub trait UiContainersExt {
    fn group<R>(&mut self, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R>;
    fn collapsing<R>(
        &mut self,
        heading: impl Into<WidgetText>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> CollapsingResponse<R>;
}

impl UiContainersExt for Ui {
    fn group<R>(&mut self, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        Frame::group(self.style()).show(self, add_contents)
    }

    fn collapsing<R>(
        &mut self,
        heading: impl Into<WidgetText>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> CollapsingResponse<R> {
        CollapsingHeader::new(heading).show(self, add_contents)
    }
}

/// `Ui` menu convenience methods.
pub trait UiMenuExt {
    fn menu_button<'a, R>(
        &mut self,
        atoms: impl IntoAtoms<'a>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>>;

    fn menu_image_button<'a, R>(
        &mut self,
        image: impl Into<Image<'a>>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>>;

    fn menu_image_text_button<'a, R>(
        &mut self,
        image: impl Into<Image<'a>>,
        title: impl Into<WidgetText>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>>;
}

impl UiMenuExt for Ui {
    fn menu_button<'a, R>(
        &mut self,
        atoms: impl IntoAtoms<'a>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>> {
        let (response, inner) = if menu::is_in_menu(self) {
            menu::SubMenuButton::new(atoms).ui(self, add_contents)
        } else {
            menu::MenuButton::new(atoms).ui(self, add_contents)
        };
        InnerResponse::new(inner.map(|i| i.inner), response)
    }

    fn menu_image_button<'a, R>(
        &mut self,
        image: impl Into<Image<'a>>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>> {
        let (response, inner) = if menu::is_in_menu(self) {
            menu::SubMenuButton::from_button(
                Button::image(image).right_text(menu::SubMenuButton::RIGHT_ARROW),
            )
            .ui(self, add_contents)
        } else {
            menu::MenuButton::from_button(Button::image(image)).ui(self, add_contents)
        };
        InnerResponse::new(inner.map(|i| i.inner), response)
    }

    fn menu_image_text_button<'a, R>(
        &mut self,
        image: impl Into<Image<'a>>,
        title: impl Into<WidgetText>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>> {
        let (response, inner) = if menu::is_in_menu(self) {
            menu::SubMenuButton::from_button(
                Button::image_and_text(image, title).right_text(menu::SubMenuButton::RIGHT_ARROW),
            )
            .ui(self, add_contents)
        } else {
            menu::MenuButton::from_button(Button::image_and_text(image, title))
                .ui(self, add_contents)
        };
        InnerResponse::new(inner.map(|i| i.inner), response)
    }
}

/// Trait imports for users opting into explicit extension style.
pub mod prelude {
    pub use super::{UiColorExt, UiContainersExt, UiMenuExt, UiTextExt, UiWidgetsExt};
}
