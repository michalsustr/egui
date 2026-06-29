use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

#[test]
fn facade_ui_button_helper_is_available() {
    let harness = Harness::new_ui(|ui| {
        _ = ui.button("Facade button");
    });

    harness.get_by_label("Facade button");
}

#[test]
fn facade_ui_checkbox_helper_is_available() {
    let mut checked = false;
    let harness = Harness::new_ui(|ui| {
        _ = ui.checkbox(&mut checked, "Facade checkbox");
    });

    harness.get_by_label("Facade checkbox");
}

#[test]
fn facade_ui_menu_button_helper_is_available() {
    let mut harness = Harness::new_ui(|ui| {
        _ = ui.menu_button("Facade menu", |ui| {
            _ = ui.button("Facade menu item");
        });
    });

    harness.get_by_label("Facade menu").click();
    harness.step();
    harness.get_by_label("Facade menu item");
}

#[test]
fn facade_ui_text_edit_singleline_helper_is_available() {
    let mut text = "hello".to_owned();
    let harness = Harness::new_ui(|ui| {
        _ = ui.text_edit_singleline(&mut text);
    });

    harness.get_by_role(Role::TextInput);
}
