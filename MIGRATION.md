# Migration Guide: `egui-core` / `egui-components` Split

`egui` now acts as a compatibility facade over two internal crates:

- `egui-core`: immediate-mode UI substrate (context, input, response, layout, painting primitives).
- `egui-components`: default widgets, containers, and `Ui` helper extension traits.

Most existing `egui` user code keeps compiling unchanged.

## Import Guidance

### Keep existing imports (recommended for most apps)

```rust
use egui::{self, *};
```

This keeps batteries-included behavior (helpers like `ui.button`, `ui.checkbox`, `ui.menu_button`, `ui.text_edit_singleline`).

### Use explicit split imports (for crate-boundary clarity)

```rust
use egui::core::{self, Ui};
use egui::components::{
    self,
    UiContainersExt as _,
    UiMenuExt as _,
    UiTextExt as _,
    UiWidgetsExt as _,
};
```

Notes:

- The helper methods live in `egui-components` extension traits.
- Bring the trait(s) into scope to call helper methods on `egui::core::Ui`.
- `egui::prelude::*` re-exports the common helper traits.

## Old -> New Mapping

| Old location (before split) | New owning crate | New path |
| --- | --- | --- |
| `egui::Ui` core semantics | `egui-core` | `egui::core::Ui` |
| `egui::Context` | `egui-core` | `egui::core::Context` |
| `egui::Response` | `egui-core` | `egui::core::Response` |
| `egui::Widget` trait | `egui-core` | `egui::core::Widget` |
| `egui::Button` | `egui-components` | `egui::components::Button` |
| `egui::Checkbox` | `egui-components` | `egui::components::Checkbox` |
| `egui::Slider` | `egui-components` | `egui::components::Slider` |
| `egui::TextEdit` | `egui-components` | `egui::components::TextEdit` |
| `egui::ComboBox` | `egui-components` | `egui::components::ComboBox` |
| `egui::Window` | `egui-components` | `egui::components::Window` |
| `egui::ScrollArea` | `egui-components` | `egui::components::ScrollArea` |
| `egui::Grid` | `egui-components` | `egui::components::Grid` |
| `egui::Ui::button` helper | `egui-components` | `egui::components::UiWidgetsExt::button` |
| `egui::Ui::checkbox` helper | `egui-components` | `egui::components::UiWidgetsExt::checkbox` |
| `egui::Ui::text_edit_singleline` helper | `egui-components` | `egui::components::UiTextExt::text_edit_singleline` |
| `egui::Ui::menu_button` helper | `egui-components` | `egui::components::UiMenuExt::menu_button` |
| `egui::Ui::group` helper | `egui-components` | `egui::components::UiContainersExt::group` |

## Compatibility Notes

- The `egui` facade re-exports both `egui-core` and `egui-components` APIs.
- Existing source-compatible helper usage through `egui` remains supported.
- For long-term explicitness, migrate library internals toward `egui::core` + `egui::components`.
