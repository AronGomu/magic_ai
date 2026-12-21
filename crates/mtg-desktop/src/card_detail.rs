//! Text is the primary card face, including when artwork is unavailable.
use crate::deck_document::CardInfo;
use eframe::egui::{Color32, RichText, Ui};

pub(crate) fn show(ui: &mut Ui, name: &str, info: Option<&CardInfo>) {
    let Some(info) = info else {
        ui.strong(name);
        ui.label("Details unavailable for this exact name.");
        return;
    };
    if name != info.name && !info.card_faces.iter().any(|f| f.name == name) {
        ui.label(format!("Listed as {name}"));
    }
    let mut face = |title: &str, cost: Option<&str>, types: Option<&str>, rules: Option<&str>| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(title)
                    .strong()
                    .color(Color32::from_rgb(240, 198, 128)),
            );
            if let Some(cost) = cost.filter(|c| !c.is_empty()) {
                ui.monospace(cost);
            }
        });
        ui.strong(types.unwrap_or("Type unavailable"));
        ui.label(rules.unwrap_or("Rules text unavailable"));
        ui.separator();
    };
    if info.card_faces.is_empty() {
        face(
            &info.name,
            info.mana_cost.as_deref(),
            info.type_line.as_deref(),
            info.oracle_text.as_deref(),
        );
    } else {
        for f in &info.card_faces {
            face(
                &f.name,
                f.mana_cost.as_deref(),
                f.type_line.as_deref(),
                f.oracle_text.as_deref(),
            );
        }
    }
}
