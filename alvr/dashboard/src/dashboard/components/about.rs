use alvr_common::ALVR_VERSION;
use alvr_gui_common::theme;
use eframe::egui::{Frame, RichText, ScrollArea, Ui};

pub fn about_tab_ui(ui: &mut Ui) {
    ui.label(RichText::new("TEC VR Connect 360").size(30.0));
    ui.label("TEC Alessandro 360");
    ui.add_space(10.0);
    ui.label(format!(
        "Projeto independente, feito a partir do ALVR v{}, sem vínculo com a equipe original.",
        *ALVR_VERSION
    ));
    ui.hyperlink_to("ALVR no GitHub", "https://github.com/alvr-org/ALVR");
    ui.hyperlink_to(
        "Doar para o projeto ALVR",
        "https://opencollective.com/alvr",
    );
    ui.add_space(10.0);
    ui.label("Licença:");
    Frame::group(ui.style())
        .fill(theme::DARKER_BG)
        .inner_margin(theme::FRAME_PADDING)
        .show(ui, |ui| {
            ScrollArea::new([false, true])
                .id_salt("license_scroll")
                .show(ui, |ui| ui.label(include_str!("../../../../../LICENSE")))
        });
}
