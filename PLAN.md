# Egui Core/Components Split Plan (0.35 Refresh)

## Goal

Split the current `crates/egui` into:

- `crates/egui-core`: semantic substrate (layout/input/response/state/painting primitives).
- `crates/egui-components`: default widget/container implementations + `Ui` convenience APIs.
- `crates/egui`: compatibility facade that preserves current end-user ergonomics.

This plan is adapted for the current `0.35.0` repository state and is intended to be executed from scratch.

## Current Component Inventory And Target Move

### 1) Widget modules (`crates/egui/src/widgets/*`)

Move these to `egui-components`:

- `button.rs` (`Button`)
- `checkbox.rs` (`Checkbox`)
- `drag_value.rs` (`DragValue`)
- `hyperlink.rs` (`Link`, `Hyperlink`)
- `image.rs` (`Image`, `ImageSource`, image helpers)
- `label.rs` (`Label`)
- `progress_bar.rs` (`ProgressBar`)
- `radio_button.rs` (`RadioButton`)
- `separator.rs` (`Separator`)
- `slider.rs` (`Slider`, `SliderClamping`, `SliderOrientation`)
- `spinner.rs` (`Spinner`)
- `text_edit/*` (`TextEdit`, `TextEditState`, `TextEditOutput`, `TextBuffer`)
- `color_picker.rs` (widget-level color editor helpers and `Alpha`)
- `widgets/mod.rs` exports and helper functions:
  - `reset_button*`
  - `global_theme_preference_*`

Keep in `egui-core`:

- A minimal `Widget` trait (or equivalent) and `WidgetWithState` trait.
- Only abstractions required to host external/custom widgets.

### 2) Container modules (`crates/egui/src/containers/*`)

Move these to `egui-components`:

- `area.rs` (`Area`, `AreaState`)
- `close_tag.rs` (`ClosableTag`)
- `collapsing_header.rs` (`CollapsingHeader`, `CollapsingResponse`)
- `combo_box.rs` (`ComboBox`)
- `frame.rs` (`Frame`)
- `menu.rs` (`MenuBar`, `MenuButton`, `SubMenuButton`, menu internals)
- `modal.rs` (`Modal`, `ModalResponse`)
- `panel.rs` (`SidePanel`, `TopBottomPanel`, `CentralPanel`, `PanelState`)
- `popup.rs` (`Popup`, `PopupAnchor`, `PopupKind`, etc.)
- `resize.rs` (`Resize`)
- `scene.rs` (`Scene`, `DragPanButtons`)
- `scroll_area.rs` (`ScrollArea`, scrollbar types/state)
- `sides.rs` (`Sides`)
- `tooltip.rs` (`Tooltip`)
- `window.rs` (`Window`, `WindowDrag`)
- `containers/mod.rs` re-exports

### 3) Layout component module

Move to `egui-components::layout`:

- `grid.rs` -> `layout/grid.rs` (`Grid`, `GridLayout`, state/persistence behavior)

### 4) `Ui` convenience/component-construction methods (`crates/egui/src/ui.rs`)

Move out of core `Ui` and into extension traits in `egui-components`:

- Text/label helpers:
  - `label`, `colored_label`, `heading`, `monospace`, `code`, `small`, `strong`, `weak`
- Link/text entry helpers:
  - `link`, `hyperlink`, `hyperlink_to`
  - `text_edit_singleline`, `text_edit_multiline`, `code_editor`
- Input widgets:
  - `button`, `small_button`, `checkbox`, `toggle_value`
  - `radio`, `radio_value`, `selectable_label`, `selectable_value`
  - `separator`, `spinner`, `drag_angle`, `drag_angle_tau`, `image`
  - all `color_edit_button_*`
- Container shortcuts:
  - `group`, `collapsing`
- Menu shortcuts:
  - `menu_button`, `menu_image_button`, `menu_image_text_button`

Keep in `egui-core::Ui`:

- Layout, allocation, interaction, clipping, style access, transform/layer control, state/id tools, and other substrate semantics.

### 5) Public enum alignment

`WidgetType` currently includes built-in component identities (`Button`, `Checkbox`, `Window`, etc.).

Recommended:

- Keep `WidgetType` in `egui-core` as the semantic/accessibility classification enum.
- Continue allowing components from `egui-components` to emit these variants.
- Optionally add a feature-gated/extension hook for third-party custom component kinds later.

## What Should Remain In `egui-core`

From current `crates/egui/src`, retain substrate modules and concepts:

- `context`, `data`, `id`, `input_state`, `interaction`, `layout`, `response`, `sense`
- `memory`, `pass_state`, `hit_test`, `placer`, `layers`, `widget_rect`
- `painter`, `style`, `ui`, `ui_builder`, `ui_stack`, `widget_text`, `atomics`
- `cache`, `load` primitives, `text_selection` substrate, `plugin`, `viewport`, `os`, `util`, `callstack`, etc.

Core rule: no direct dependency on concrete default component implementations.

## Target Crate Surface

### `egui-core`

- Exports `Ui`, `Context`, `Response`, layout/input/state primitives, painting/text primitives.
- Exports `Widget` trait abstraction for pluggable components.
- Does **not** define `ui.button(...)`-style concrete shortcuts.

### `egui-components`

- Depends on `egui-core`.
- Exports all default widgets, containers, layout components (`layout::Grid`), and compatibility helpers.
- Provides extension traits (e.g. `UiTextExt`, `UiWidgetsExt`, `UiColorExt`, `UiContainersExt`, `UiMenuExt`) implementing moved `Ui` shortcuts.
- Offers a `prelude` that brings extension traits into scope.

### `egui` facade

- Depends on both `egui-core` and `egui-components`.
- Re-exports both crates for current batteries-included behavior.
- Re-exports extension traits in a way that preserves existing examples with minimal/no changes.

## Phased Migration Plan

**Mandatory move rule (history preservation):**

- For any existing file relocation in this migration, use `git mv` (not copy+delete) so `git log --follow` and rename detection preserve history.
- This applies to all moved modules (`widgets/*`, `containers/*`, `grid.rs`, and any moved tests/docs).
- Only newly created files should be added normally; only relocations must use `git mv`.

1. **[x] Scaffold split crates + extract core + move components**
   - Add crates: `crates/egui-core`, `crates/egui-components`.
   - Update root `Cargo.toml` workspace members and workspace dependencies.
   - Make `egui-core` build from the current `egui` source tree (initially via path-based compatibility wiring if needed).
   - Relocate `widgets/*`, `containers/*`, and `grid.rs` into `crates/egui-components` using `git mv`.
   - Place grid under `crates/egui-components/src/layout/grid.rs`.
   - Keep temporary compatibility wiring until the facade migration is complete.
   - Note: completed by scaffolding `egui-core`/`egui-components`, moving modules with `git mv`, and path-wiring `crates/egui/src/lib.rs` to the relocated component sources for compile-stable compatibility.

2. **[x] Move `Ui` shortcuts to extension traits**
   - Add `egui-components` `Ui` extension traits grouped by concern (`UiTextExt`, `UiWidgetsExt`, `UiColorExt`, `UiContainersExt`, `UiMenuExt`).
   - Leave temporary forwarding/inherent compatibility as needed during migration.
   - Note: completed by introducing grouped `Ui` extension traits in `egui-components` and converting core `Ui` convenience methods into compatibility forwarders to the trait implementations.

3. **[x] Rebuild `egui` facade compatibility**
   - Add explicit facade surface (`egui::core`, `egui::components`) while preserving root-level ergonomic re-exports.
   - Add an `egui::prelude` (and/or root-level trait re-exports) so moved `Ui` methods remain easy to use.
   - Note: completed by adding `egui::core`, `egui::components`, and `egui::prelude` namespace re-exports while retaining existing root-level exports and trait re-exports for compatibility.

4. **[x] Update internal dependents**
   - Verify workspace and critical dependent crates build against the split architecture.
   - Update architecture/readme/crate docs to reflect new boundaries.
   - Note: completed by validating `cargo check --workspace` plus targeted dependent checks (`eframe`, `egui-winit`, `egui-wgpu`, `egui_glow`), and updating architecture plus crate/readme docs to document `egui` facade vs `egui-core`/`egui-components` boundaries.

5. **[x] Validation and rollout safety**
   - Add focused facade compatibility tests in `tests/egui_tests/tests/` (e.g. a new `facade_compat.rs`) covering common helpers:
     - `ui.button(...)`
     - `ui.checkbox(...)`
     - `ui.menu_button(...)`
     - `ui.text_edit_singleline(...)`
   - Add/refresh migration guide at repo root (e.g. `MIGRATION.md`) with old-usage to split-architecture mapping.
   - Note: completed by adding `tests/egui_tests/tests/facade_compat.rs`, refreshing root `MIGRATION.md` with old-usage to split mapping, and running required workspace validation checks plus the targeted facade compatibility test.

## How To Validate Correctness

Use the following correctness gates before merging each migration PR:

1. **Compile/API correctness**
   - `cargo check --workspace`
   - `cargo check --workspace --all-features`
   - `cargo check --workspace --all-targets`
   - Goal: no unresolved imports, trait-method resolution regressions, or feature-flag breakage.

2. **History preservation correctness (mandatory)**
   - Verify all relocations were done with `git mv`.
   - Reject PRs that move existing files via copy+delete.
   - Spot-check with:
     - `git diff --name-status` (expect `R...` rename entries for moved files)
     - `git log --follow -- <moved-file>` (history remains traceable)

3. **Behavioral parity of core interactions**
   - Run existing test suites (`cargo test --workspace` and crate-specific tests where needed).
   - Ensure unchanged behavior for input, focus, scrolling, menu lifecycle, popup lifecycle, and accessibility metadata.
   - For changed files, add regression tests that compare old facade usage (`egui`) vs new split usage (`egui-core` + `egui-components`).

4. **Facade compatibility checks**
   - Add compile tests/examples proving common code still works:
     - `ui.button(...)`, `ui.checkbox(...)`, `ui.menu_button(...)`, `ui.text_edit_singleline(...)`, etc.
   - Verify old import patterns remain valid through `egui` facade, and new explicit split imports also compile.

5. **Demo and example verification**
   - Build and run key demos/examples that heavily use widgets/containers.
   - Confirm no visual/interaction regressions in representative flows:
     - windows/panels
     - scroll areas + grid/table-like layouts
     - menus/popups/tooltips
     - text edit and selection

6. **Feature and platform matrix sanity**
   - Validate at least:
     - default features
     - `--no-default-features`
     - `--all-features`
   - Smoke-check integration crates still compile (`eframe`, `egui-winit`, `egui-wgpu`, `egui_glow`).

7. **Documentation correctness**
   - Ensure all docs/snippets compile and reflect the new crate boundaries.
   - Update references in `README.md`, crate docs, and `ARCHITECTURE.md` in the same PR series.

8. **Release readiness criteria**
   - No public API removals in facade without deprecation path.
   - Migration guide includes old symbol -> new location mapping.
   - Changelog includes a split overview, compatibility guarantees, and known limitations.

## Key Risks And Mitigations

- **Trait method resolution regressions (`ui.button`)**
  - Mitigate with a strongly documented prelude strategy and facade-level re-exports.
- **Large internal import churn**
  - Mitigate with staged PRs: core extraction, component move, facade polish.
- **Compatibility API breakage**
  - Keep compatibility shims in `egui-components` initially; remove in a later cycle.
- **Cross-crate documentation drift**
  - Update all public docs/examples in the same migration window as facade stabilization.

## Suggested PR Breakdown

1. PR1: Scaffold `egui-core`/`egui-components`, extract core, and move widgets/containers/grid (with `grid` under `layout/`).
2. PR2: Move `Ui` convenience methods to extension traits.
3. PR3: Rework `egui` facade exports + workspace-wide migration fixes.
4. PR4: Docs, migration guide, compatibility tests, cleanup.
