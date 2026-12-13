use super::Dialog;
use crate::brand;

/// Help ▸ About Plunder Ledger: the app, the upstream credit, its contributors and the AI models
/// that helped. The credits are compiled in (`crate::credits`, docs/contributors.md); names and
/// links come from `crate::brand`.
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog, pirate_speak: bool) {
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, tab).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => {
            ui.label(egui::RichText::new(brand::BASED_ON).weak());
            crate::credits::contributors_ui(ui)
        }
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.horizontal(|ui| {
                // Three clicks on the icon open the Hillyard ledger (crate::eggs).
                let (rect, icon) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::click());
                icon.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} icon", brand::APP_NAME)));
                crate::eggs::about_click(ui.ctx(), icon.clicked());
                brand::icon::paint(ui, rect);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.heading(crate::channel::name());
                    ui.label(format!("Version {}", crate::channel::version()));
                    if let Some(commit) = crate::channel::commit() {
                        ui.label(egui::RichText::new(format!("Built from {commit}")).small());
                    }
                    ui.label(egui::RichText::new(format!("Part of {}", brand::SUITE_NAME)).weak());
                });
            });
            ui.add_space(6.0);
            ui.label(egui::RichText::new(brand::tagline(pirate_speak)).italics());
            ui.label(brand::DESCRIPTION);
            ui.add_space(6.0);
            ui.label(brand::BASED_ON);
            ui.label(egui::RichText::new(brand::COPYRIGHT).weak());
            ui.hyperlink_to(brand::HOMEPAGE.trim_start_matches("https://"), brand::HOMEPAGE);
            if crate::eggs::about_click(ui.ctx(), false) {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(crate::eggs::LEDGER_HEADING).strong());
                for entry in crate::eggs::LEDGER {
                    ui.label(entry);
                }
            }
        }
    }
}
