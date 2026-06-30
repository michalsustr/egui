#[test]
fn facade_prelude_keeps_ui_helpers_ergonomic() {
    use egui::prelude::*;

    egui::__run_test_ui(|ui| {
        let mut checked = false;
        let mut text = String::from("hello");

        let response = ui.button("Facade button");
        ui.checkbox(&mut checked, "Facade checkbox");
        ui.menu_button("Facade menu", |ui| {
            ui.label("menu item");
        });
        ui.text_edit_singleline(&mut text);

        // Use UFCS to verify facade-owned helper traits remain available.
        let _ = egui::response_popup::ResponsePopupExt::context_menu(&response, |_ui| {});
        let _opened = egui::response_popup::ResponsePopupExt::context_menu_opened(&response);
        let _next_theme = egui::Theme::Light.small_toggle_button(ui);
    });
}

#[test]
fn facade_context_theme_and_response_traits_are_exposed() {
    fn assert_context_ext<T: egui::ContextUiExt>() {}
    fn assert_theme_ext<T: egui::ThemeUiExt>() {}
    fn assert_popup_ext<T: egui::response_popup::ResponsePopupExt>() {}

    assert_context_ext::<egui::Context>();
    assert_theme_ext::<egui::Theme>();
    assert_popup_ext::<egui::Response>();
}

#[test]
fn split_imports_work_with_components_traits() {
    egui_core::__run_test_ui(|ui| {
        let mut checked = true;
        let mut text = String::from("split");

        let response = egui_components::UiWidgetsExt::button(ui, "Split button");
        egui_components::UiWidgetsExt::checkbox(ui, &mut checked, "Split checkbox");
        egui_components::UiMenuExt::menu_button(ui, "Split menu", |ui| {
            ui.label("split menu item");
        });
        egui_components::UiTextExt::text_edit_singleline(ui, &mut text);

        let _ = egui_components::ResponsePopupExt::context_menu(&response, |_ui| {});
        let _opened = egui_components::ResponsePopupExt::context_menu_opened(&response);
    });
}

#[test]
fn split_traits_bind_to_core_types() {
    fn assert_ui_text_ext<T: egui_components::UiTextExt>() {}
    fn assert_ui_widgets_ext<T: egui_components::UiWidgetsExt>() {}
    fn assert_ui_menu_ext<T: egui_components::UiMenuExt>() {}
    fn assert_popup_ext<T: egui_components::ResponsePopupExt>() {}

    assert_ui_text_ext::<egui_core::Ui>();
    assert_ui_widgets_ext::<egui_core::Ui>();
    assert_ui_menu_ext::<egui_core::Ui>();
    assert_popup_ext::<egui_core::Response>();
}

#[test]
fn facade_context_helpers_stay_callable() {
    let ctx = egui::Context::default();
    ctx.set_fonts(egui::FontDefinitions::empty());

    let _ = ctx.run_ui(Default::default(), |ui| {
        let ui_ctx = ui.ctx().clone();
        egui::ContextUiExt::memory_ui(&ui_ctx, ui);
        egui::ContextUiExt::inspection_ui(&ui_ctx, ui);
        egui::ContextUiExt::style_ui(&ui_ctx, ui, egui::Theme::Dark);
    });
}
