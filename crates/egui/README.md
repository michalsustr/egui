# egui facade crate

`egui` is the compatibility facade for the split architecture.

It stays fully platform independent: you give it input each frame (mouse position, keyboard, window information, etc.) and it outputs meshes plus platform instructions for your integration/backend.

For migration and architecture clarity:

- `egui::core` mirrors the substrate-facing API (`egui-core`).
- `egui::components` mirrors built-in widgets/containers (`egui-components`).
- `egui::prelude` exports the `Ui*Ext` traits for moved convenience methods.

Most users should keep depending on `egui` directly for the same batteries-included ergonomics as before.
