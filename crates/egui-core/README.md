# egui-core crate

`egui-core` is the semantic substrate of the split egui architecture.

It provides:

- frame-to-frame GUI semantics (`Context`, `Ui`, `Response`, `Sense`);
- layout/input/state/painting/text primitives;
- widget abstraction traits (`Widget`, `WidgetWithState`) used by custom and built-in components.

`egui-core` does not define concrete default widget/container implementations.
Use `egui-components` for those, or depend on the `egui` facade for batteries-included ergonomics.
