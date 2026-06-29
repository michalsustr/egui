# egui-components crate

`egui-components` contains egui's built-in widgets, containers, and component-facing `Ui` extension traits.

It provides:

- default widgets and containers (`Button`, `Window`, `ScrollArea`, etc.);
- layout components such as `Grid`;
- extension traits (`UiTextExt`, `UiWidgetsExt`, `UiColorExt`, `UiContainersExt`, `UiMenuExt`) that host moved convenience methods.

`egui-components` depends on `egui-core`. Most app users can continue to depend on the `egui` facade crate instead.
