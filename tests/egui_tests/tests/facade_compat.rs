#[test]
fn facade_helpers_remain_available() {
    egui::__run_test_ui(|ui| {
        let mut enabled = true;
        let mut text = String::from("hello");
        let mut value = 3.0_f32;

        let _ = ui.label("label");
        let _ = ui.button("button");
        let _ = ui.checkbox(&mut enabled, "checkbox");
        let _ = ui.text_edit_singleline(&mut text);
        ui.menu_button("menu", |ui| {
            let _ = ui.button("inner");
        });
        let _ = ui.add(egui::Slider::new(&mut value, 0.0..=10.0));
        ui.group(|ui| {
            let _ = ui.small_button("small");
        });
    });
}

#[test]
fn split_imports_compile_and_helpers_work() {
    fn use_split_imports(ui: &mut egui::core::Ui) {
        use egui::components::{UiContainersExt, UiMenuExt, UiTextExt, UiWidgetsExt};

        let mut value = 1.0_f32;
        let mut checked = false;
        let mut text = String::new();

        let _ = UiWidgetsExt::button(ui, "button");
        let _ = UiWidgetsExt::checkbox(ui, &mut checked, "checkbox");
        let _ = UiTextExt::text_edit_singleline(ui, &mut text);
        UiMenuExt::menu_button(ui, "menu", |ui| {
            let _ = UiWidgetsExt::button(ui, "item");
        });
        UiContainersExt::group(ui, |ui| {
            let _ = UiWidgetsExt::small_button(ui, "small");
        });
        let _ = ui.add(egui::components::Slider::new(&mut value, 0.0..=10.0));
    }

    egui::__run_test_ui(use_split_imports);
}
