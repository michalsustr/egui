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

This section is intentionally reset for re-execution. The prior run is considered invalid because
`egui-core` was left as a compatibility shell instead of owning substrate code.

**Mandatory move rule (history preservation):**

- For any existing file relocation in this migration, use `git mv` (not copy+delete) so `git log --follow` and rename detection preserve history.
- This applies to all moved modules (`widgets/*`, `containers/*`, `grid.rs`, and any moved tests/docs).
- Only newly created files should be added normally; only relocations must use `git mv`.

1. **[x] Phase 1: Materialize `egui-core` as a real crate**
   - Create `crates/egui-core/src/lib.rs` and move substrate modules from `crates/egui/src` into `crates/egui-core/src` using `git mv`.
   - Minimum moved set (can include more as needed for compile integrity):
     - `context`, `data`, `id`, `id_salt`, `input_state`, `interaction`, `layout`, `response`, `sense`
     - `memory`, `pass_state`, `hit_test`, `placer`, `layers`, `widget_rect`
     - `painter`, `style`, `ui`, `ui_builder`, `ui_stack`, `widget_text`, `widget_style`, `atomics`
     - `cache`, `load`, `text_selection`, `plugin`, `viewport`, `os`, `util`, `drag_and_drop`, `gui_zoom`, `callstack`, `animation_manager`
   - Keep `Widget`/`WidgetWithState` abstractions in core (no concrete default widgets).
   - Update `crates/egui-core/Cargo.toml` to compile from `src/lib.rs` (not from `../egui/src/lib.rs`).
   - **Phase 1 acceptance gate (hard fail if unmet):**
     - `egui-core` has non-trivial source tree under `crates/egui-core/src`.
     - `egui-core/Cargo.toml` does not use `[lib].path = "../egui/src/lib.rs"` (or equivalent cross-crate lib path hack).
   - Completed 2026-06-29: moved substrate modules with `git mv`, materialized `egui-core/src/lib.rs`, removed `lib.path` indirection, and validated `cargo check -p egui-core` and `cargo check -p egui`.

2. **[x] Phase 2: Materialize `egui-components` ownership**
   - Move/retain all default widgets, containers, and `layout/grid.rs` in `crates/egui-components/src`.
   - Ensure components depend on `egui-core` types rather than reaching into `egui` internals.
   - Keep deprecated/compat helpers in components where applicable.
   - Add `egui-components/src/lib.rs` as crate root and remove crate-root path indirection.
   - **Phase 2 acceptance gate (hard fail if unmet):**
     - `egui-components/Cargo.toml` does not compile by pointing to `../egui/src/lib.rs`.
     - `Button`, `Checkbox`, `Window`, `Grid`, `TextEdit` resolve from `egui-components` exports.
   - Completed 2026-06-29: moved `widgets/*`, `containers/*`, and `grid.rs` into `crates/egui-components/src` with `git mv`, added `egui-components/src/lib.rs`, and rewired `egui`/`egui-core` to compile with component ownership in the new crate.

3. **[x] Phase 3: Extract `Ui` helper surface to extension traits**
   - Implement grouped traits in `egui-components` (`UiTextExt`, `UiWidgetsExt`, `UiColorExt`, `UiContainersExt`, `UiMenuExt`).
   - Move helper method implementations from core into trait impls.
   - In `egui-core::Ui`, keep only substrate semantics and minimal migration forwarding where strictly required.
   - Define end-state target to remove temporary forwarding in a follow-up cleanup commit if needed.
   - Completed 2026-06-29: added grouped `Ui*Ext` traits in `egui-components/src/ui_extensions.rs`, exported them from crate root + `prelude`, and converted `egui-core::Ui` helper methods to forwarding shims into the new trait implementations.

4. **[x] Phase 4: Rebuild `egui` as compatibility facade only**
   - Make `crates/egui` depend on `egui-core` + `egui-components`.
   - Re-export `egui::core`, `egui::components`, root ergonomic exports, and `egui::prelude`.
   - Ensure `egui` does not own moved implementation modules beyond facade glue.
   - **Phase 4 acceptance gate (hard fail if unmet):**
     - `crates/egui/src` no longer contains owned copies of moved core/components implementations.
     - Public facade API remains source-compatible for common usage (`ui.button`, etc.).
   - Completed 2026-06-29: converted `crates/egui` to an explicit facade (`core` + `components` + root re-exports + `prelude`), moved lingering `debug_text`/`introspection` implementation modules into `egui-core/src`, and validated `cargo check -p egui` plus `cargo check --workspace`.

5. **[x] Phase 5: Dependents, validation, docs, and migration safety**
   - Validate internal dependents (`eframe`, `egui-winit`, `egui-wgpu`, `egui_glow`, `egui_extras`, `egui_demo_lib`, `egui_demo_app`, `egui_kittest`).
   - Add/maintain focused facade compatibility tests (`tests/egui_tests/tests/facade_compat.rs`).
   - Refresh root `MIGRATION.md` with old -> new mapping and explicit import guidance.
   - Update `README.md`, crate READMEs, and `ARCHITECTURE.md` to match the final boundaries.
   - Completed 2026-06-29: validated `cargo check` for all listed dependent crates, added facade compatibility coverage in `tests/egui_tests/tests/facade_compat.rs`, refreshed root migration guidance, and updated root architecture/readme docs for final `egui` facade + `egui-core`/`egui-components` boundaries.

## How To Validate Correctness

Use the following correctness gates before merging each migration PR.
Any failed "hard fail" gate means the phase is incomplete.

1. **Compile/API correctness**
   - `cargo check --workspace`
   - `cargo check --workspace --all-features`
   - `cargo check --workspace --all-targets`
   - Goal: no unresolved imports, trait-method resolution regressions, or feature-flag breakage.

2. **Real crate-boundary correctness (hard fail)**
   - `egui-core` and `egui-components` must build from their own `src/lib.rs`.
   - Reject any approach where these crates are thin wrappers compiling `../egui/src/lib.rs`.
   - Spot-check with:
     - `cargo check -p egui-core`
     - `cargo check -p egui-components`
     - inspection of each crate's `[lib]` section in `Cargo.toml`

3. **History preservation correctness (mandatory)**
   - Verify all relocations were done with `git mv`.
   - Reject PRs that move existing files via copy+delete.
   - Spot-check with:
     - `git diff --name-status` (expect `R...` rename entries for moved files)
     - `git log --follow -- <moved-file>` (history remains traceable)

4. **Behavioral parity of core interactions**
   - Run existing test suites (`cargo test --workspace` and crate-specific tests where needed).
   - Ensure unchanged behavior for input, focus, scrolling, menu lifecycle, popup lifecycle, and accessibility metadata.
   - For changed files, add regression tests that compare old facade usage (`egui`) vs new split usage (`egui-core` + `egui-components`).

5. **Facade compatibility checks**
   - Add compile tests/examples proving common code still works:
     - `ui.button(...)`, `ui.checkbox(...)`, `ui.menu_button(...)`, `ui.text_edit_singleline(...)`, etc.
   - Verify old import patterns remain valid through `egui` facade, and new explicit split imports also compile.

6. **Demo and example verification**
   - Build and run key demos/examples that heavily use widgets/containers.
   - Confirm no visual/interaction regressions in representative flows:
     - windows/panels
     - scroll areas + grid/table-like layouts
     - menus/popups/tooltips
     - text edit and selection

7. **Feature and platform matrix sanity**
   - Validate at least:
     - default features
     - `--no-default-features`
     - `--all-features`
   - Smoke-check integration crates still compile (`eframe`, `egui-winit`, `egui-wgpu`, `egui_glow`).

8. **Documentation correctness**
   - Ensure all docs/snippets compile and reflect the new crate boundaries.
   - Update references in `README.md`, crate docs, and `ARCHITECTURE.md` in the same PR series.

9. **Release readiness criteria**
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

1. PR1: Move substrate modules to `egui-core/src` and make `egui-core` compile independently.
2. PR2: Move/finish components in `egui-components/src` (`widgets`, `containers`, `layout/grid`) and compile independently.
3. PR3: Move `Ui` helper implementations to extension traits in `egui-components`.
4. PR4: Rebuild `egui` facade (`core`/`components`/`prelude`) for compatibility.
5. PR5: Internal dependents, compatibility tests, migration guide, docs, and cleanup.
