#![expect(clippy::float_cmp)]
#![expect(clippy::manual_range_contains)]
#![cfg_attr(feature = "document-features", doc = document_features::document_features!())]

mod animation_manager;
mod atomics;
pub mod cache;
#[path = "../../egui-components/src/containers/mod.rs"]
pub mod containers;
mod context;
mod data;
#[path = "../../egui/src/debug_text.rs"]
pub mod debug_text;
mod drag_and_drop;
#[path = "../../egui-components/src/layout/grid.rs"]
pub(crate) mod grid;
pub mod gui_zoom;
mod hit_test;
mod id;
mod id_salt;
mod input_state;
mod interaction;
pub mod layers;
mod layout;
pub mod load;
mod memory;
pub mod os;
mod painter;
mod pass_state;
pub(crate) mod placer;
pub mod plugin;
pub mod response;
mod sense;
pub mod style;
pub mod text_selection;
#[path = "../../egui/src/introspection.rs"]
pub mod introspection;
mod ui;
mod ui_builder;
#[path = "../../egui-components/src/ui_extensions.rs"]
mod ui_extensions;
mod ui_stack;
pub mod util;
pub mod viewport;
mod widget;
mod widget_rect;
pub mod widget_style;
pub mod widget_text;
#[path = "../../egui-components/src/widgets/mod.rs"]
pub mod widgets;

#[cfg(feature = "callstack")]
#[cfg(debug_assertions)]
mod callstack;

pub use accesskit;

pub use epaint;
pub use epaint::ecolor;
pub use epaint::emath;

#[cfg(feature = "color-hex")]
pub use ecolor::hex_color;
pub use ecolor::{Color32, Rgba};
pub use emath::{
    Align, Align2, NumExt, Pos2, Rangef, Rect, RectAlign, Vec2, Vec2b, lerp, pos2, remap,
    remap_clamp, vec2,
};
pub use epaint::{
    ClippedPrimitive, ColorImage, CornerRadius, Direction, ImageData, Margin, Mesh, PaintCallback,
    PaintCallbackInfo, Shadow, Shape, Stroke, StrokeKind, TextureHandle, TextureId, mutex,
    text::{FontData, FontDefinitions, FontFamily, FontId, FontTweak},
    textures::{TextureFilter, TextureOptions, TextureWrapMode, TexturesDelta},
};

pub mod text {
    pub use crate::text_selection::CCursorRange;
    pub use epaint::text::{
        ByteIndex, ByteRange, CharIndex, CharRange, FontData, FontDefinitions, FontFamily, Fonts,
        Galley, LayoutJob, LayoutSection, TextFormat, TextWrapping, cursor::CCursor,
    };
}

pub use self::{
    atomics::*,
    containers::{menu::MenuBar, *},
    context::{Context, RepaintCause, RequestRepaintInfo},
    data::{
        Key, UserData,
        input::*,
        output::{
            self, CursorIcon, CustomCursorImage, FullOutput, OpenUrl, OutputCommand,
            PlatformOutput, UserAttentionType, WidgetInfo,
        },
    },
    drag_and_drop::DragAndDrop,
    epaint::text::TextWrapMode,
    grid::Grid,
    id::{AsId, Id, IdMap, IdSet},
    id_salt::{AsIdSalt, IdSalt},
    input_state::{InputOptions, InputState, MultiTouchInfo, PointerState, SurrenderFocusOn},
    layers::{LayerId, Order},
    layout::*,
    load::SizeHint,
    memory::{FocusDirection, Memory, Options, Theme, ThemePreference},
    painter::Painter,
    plugin::Plugin,
    response::{InnerResponse, Response},
    sense::Sense,
    style::{FontSelection, Spacing, Style, TextStyle, Visuals},
    text::{Galley, TextFormat},
    ui::Ui,
    ui_builder::{IdSource, UiBuilder},
    ui_stack::*,
    viewport::*,
    widget::{Widget, WidgetWithState},
    widget_rect::{InteractOptions, WidgetRect, WidgetRects},
    widget_text::{RichText, WidgetText},
    widgets::*,
};
pub use self::widgets::text_edit;

pub(crate) use containers::{area, resize};
pub use containers::scroll_area;

/// The minus character: <https://www.compart.com/en/unicode/U+2212>
pub const MINUS_CHAR_STR: &str = "−";

/// The different semantic types of widgets in egui.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum WidgetType {
    Label,
    Link,
    TextEdit,
    Button,
    Checkbox,
    RadioButton,
    RadioGroup,
    SelectableLabel,
    ComboBox,
    Slider,
    DragValue,
    ColorButton,
    Image,
    CollapsingHeader,
    Panel,
    ProgressIndicator,
    Window,
    ResizeHandle,
    ScrollBar,
    Other,
}

/// For use in tests; especially doctests.
pub fn __run_test_ctx(mut run_ui: impl FnMut(&Context)) {
    let ctx = Context::default();
    ctx.set_fonts(FontDefinitions::empty()); // prevent fonts from being loaded (save CPU time)
    let _ = ctx.run_ui(Default::default(), |ui| {
        run_ui(ui.ctx());
    });
}

/// For use in tests; especially doctests.
pub fn __run_test_ui(mut add_contents: impl FnMut(&mut Ui)) {
    let ctx = Context::default();
    ctx.set_fonts(FontDefinitions::empty()); // prevent fonts from being loaded (save CPU time)
    let _ = ctx.run_ui(Default::default(), |ui| {
        add_contents(ui);
    });
}

pub fn accesskit_root_id() -> Id {
    Id::new("accesskit_root")
}
