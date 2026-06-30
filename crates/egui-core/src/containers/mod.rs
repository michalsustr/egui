//! Core container substrate and exceptions that stay in egui-core.

pub(crate) mod area;
#[path = "../../../egui-components/src/containers/close_tag.rs"]
mod close_tag;
#[path = "../../../egui-components/src/containers/collapsing_header.rs"]
pub mod collapsing_header;
#[path = "../../../egui-components/src/containers/combo_box.rs"]
mod combo_box;
pub mod frame;
#[path = "../../../egui-components/src/containers/menu.rs"]
pub mod menu;
#[path = "../../../egui-components/src/containers/modal.rs"]
pub mod modal;
#[path = "../../../egui-components/src/containers/panel.rs"]
pub mod panel;
#[path = "../../../egui-components/src/containers/popup.rs"]
mod popup;
#[path = "../../../egui-components/src/containers/resize.rs"]
pub(crate) mod resize;
#[path = "../../../egui-components/src/containers/scene.rs"]
mod scene;
#[path = "../../../egui-components/src/containers/scroll_area.rs"]
pub mod scroll_area;
#[path = "../../../egui-components/src/containers/sides.rs"]
mod sides;
#[path = "../../../egui-components/src/containers/tooltip.rs"]
mod tooltip;
#[path = "../../../egui-components/src/containers/window.rs"]
pub(crate) mod window;

pub use {
    area::{Area, AreaState},
    close_tag::ClosableTag,
    collapsing_header::{CollapsingHeader, CollapsingResponse},
    combo_box::*,
    frame::Frame,
    modal::{Modal, ModalResponse},
    panel::*,
    popup::*,
    resize::Resize,
    scene::{DragPanButtons, Scene},
    scroll_area::ScrollArea,
    sides::Sides,
    tooltip::*,
    window::{Window, WindowDrag},
};
