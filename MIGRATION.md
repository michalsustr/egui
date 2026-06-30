# Migration Guide: core/components/facade split

This guide explains how to move between the split crates:

- `egui-core`: semantic runtime substrate (`Context`, `Ui`, `Response`, layout/input/state/paint primitives).
- `egui-components`: default widgets/containers/layout helpers + extension traits for `Ui` and `Response`.
- `egui`: compatibility facade that re-exports both crates and keeps batteries-included ergonomics.

## Keep existing `egui` usage

Most applications can keep existing imports:

- Keep using `egui` for `ui.button(..)`, `ui.checkbox(..)`, `ui.menu_button(..)`, `ui.text_edit_singleline(..)`, etc.
- Bring facade extension helpers into scope with:
  - `use egui::prelude::*;`

The facade prelude includes:

- component extension traits (`UiTextExt`, `UiWidgetsExt`, `UiColorExt`, `UiContainersExt`, `UiMenuExt`);
- popup extensions (`ResponsePopupExt`);
- facade helpers for `Context` and `Theme` (`ContextUiExt`, `ThemeUiExt`).

## New split imports

For explicit split usage:

- Import substrate types from `egui_core` (`Context`, `Ui`, `Response`, state/layout primitives).
- Import default widgets/containers and extension traits from `egui_components`.
- Prefer:
  - `use egui_components::prelude::*;`

This provides the moved `Ui` helpers and `Response` popup helpers for `egui_core` types.

## Symbol mapping highlights

Widgets/containers/layout helpers moved to `egui-components`:

- `Button`, `Checkbox`, `DragValue`, `Hyperlink`, `Label`, `ProgressBar`, `RadioButton`, `Separator`, `Slider`, `Spinner`, `TextEdit`.
- `CollapsingHeader`, `ComboBox`, `Modal`, `Panel` types, `Popup`, `Resize`, `ScrollArea`, `Tooltip`, `Window`, and related helpers.
- `Grid` component API (the widget-facing API).

Substrate kept in `egui-core`:

- `Context`, `Ui`, `Response`, `Widget`, `WidgetWithState`, input/state/runtime/layout primitives.
- `Image` and image source primitives.
- `Area`, `Frame`.
- `GridLayout` and grid state/persistence substrate.

Facade-only helper surfaces in `egui`:

- `Context` debug/inspection helpers via `ContextUiExt`:
  - `memory_ui`, `inspection_ui`, `style_ui`.
- `Theme` toggle helper via `ThemeUiExt`:
  - `small_toggle_button`.
- `Response` popup helpers via `response_popup::ResponsePopupExt`:
  - `context_menu`, `context_menu_opened`.
- `gui_zoom::zoom_menu_buttons`.

## Import guidance for helper methods

If helper methods are not found, add the matching trait import:

- For facade users:
  - `use egui::prelude::*;`
  - or targeted imports: `use egui::{ContextUiExt, ThemeUiExt}; use egui::response_popup::ResponsePopupExt;`
- For split users:
  - `use egui_components::prelude::*;`
  - or targeted imports: `use egui_components::{UiTextExt, UiWidgetsExt, UiColorExt, UiContainersExt, UiMenuExt, ResponsePopupExt};`

This keeps method resolution explicit while preserving old facade ergonomics.
