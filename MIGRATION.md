# MIGRATION: egui Split Architecture

This repository now uses a split architecture with three crates:

- `egui-core`: semantic substrate (`Ui`, `Context`, layout/input/state primitives, painting primitives).
- `egui-components`: built-in widgets/containers and `Ui` extension traits.
- `egui`: compatibility facade that re-exports both surfaces for batteries-included usage.

## Compatibility at a glance

If your app already depends on `egui`, existing helper calls still work:

- `ui.button(...)`
- `ui.checkbox(...)`
- `ui.menu_button(...)`
- `ui.text_edit_singleline(...)`

No import changes are required for common facade usage.

## Old usage to split mapping

| Previous usage | Split architecture equivalent | Notes |
| --- | --- | --- |
| `use egui::*;` | `use egui::*;` | Facade remains source-compatible for common usage. |
| `egui::Ui`, `egui::Context`, `egui::Response`, `egui::Id`, `egui::Sense` | `egui_core::{Ui, Context, Response, Id, Sense}` or `egui::core::{...}` | Substrate types live in core. |
| `egui::Button`, `egui::Checkbox`, `egui::TextEdit`, `egui::Window`, `egui::Grid` | `egui_components::{Button, Checkbox, TextEdit, Window, Grid}` or `egui::components::{...}` | Built-in components live in components. |
| `ui.button(...)`, `ui.checkbox(...)`, `ui.menu_button(...)`, `ui.text_edit_singleline(...)` | `egui_components` extension traits (`UiWidgetsExt`, `UiMenuExt`, `UiTextExt`) or keep using `egui` facade | Facade re-exports traits at root and in `egui::prelude`. |
| `use egui::prelude::*;` | `use egui::prelude::*;` or `use egui_components::prelude::*;` | Brings moved `Ui` helper traits into scope explicitly. |

## Recommended migration path

1. Keep using the `egui` facade for the least friction.
2. For explicit split boundaries, switch imports to:
   - substrate types from `egui-core` (or `egui::core`)
   - default widgets/containers and helper traits from `egui-components` (or `egui::components`)
3. Prefer prelude imports when you rely on many helper methods:
   - `use egui::prelude::*;`
   - or `use egui_components::prelude::*;`
