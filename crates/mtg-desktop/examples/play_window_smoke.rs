//! Render a real native live-play viewport at a human choice, then close it.
use eframe::{egui, icon_data::IconDataExt};
use mtg_desktop::client::ClientApp;
use mtg_runner::session::{Control, Status};
use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
};
type Capture = Arc<Mutex<Option<Result<(), String>>>>;
struct Probe {
    app: ClientApp,
    output: PathBuf,
    passes: u8,
    requested: bool,
    result: Capture,
}
impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.app.show(ui);
        self.passes = self.passes.saturating_add(1);
        let ready = self.app.match_app().is_none_or(|app| {
            app.update().frame.as_ref().is_some_and(|f| {
                matches!(
                    f.status,
                    Status::Decision {
                        control: Control::Human,
                        ..
                    }
                )
            })
        });
        if !self.requested && self.passes >= 3 && ready {
            self.requested = true;
            let output = self.output.clone();
            let result = self.result.clone();
            let ctx = ui.ctx().clone();
            ui.ctx().request_screenshot(move |image| {
                let icon = egui::IconData {
                    rgba: image.as_raw().to_vec(),
                    width: image.size[0] as u32,
                    height: image.size[1] as u32,
                };
                let saved = icon.to_png_bytes().and_then(|png| {
                    std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&output)
                        .and_then(|mut f| f.write_all(&png))
                        .map_err(|e| e.to_string())
                });
                *result.lock().unwrap() = Some(saved);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            });
        } else if !self.requested {
            ui.ctx().request_repaint();
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: play_window_smoke MATCH_CONFIG|--selection OUTPUT.png".into());
    }
    let config = if args[0] == "--selection" {
        None
    } else {
        Some(serde_json::from_str(&std::fs::read_to_string(&args[0])?)?)
    };
    let output = PathBuf::from(&args[1]);
    if output.exists() {
        return Err("use a new screenshot path".into());
    }
    let result: Capture = Arc::new(Mutex::new(None));
    let capture = result.clone();
    eframe::run_native(
        "Magic AI — Play",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1500.0, 960.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            mtg_desktop::ui::configure(&cc.egui_ctx);
            Ok(Box::new(Probe {
                app: match config {
                    Some(config) => {
                        ClientApp::development(config, mtg_core::Player::One, &cc.egui_ctx)
                    }
                    None => ClientApp::default(),
                },
                output,
                passes: 0,
                requested: false,
                result: capture,
            }))
        }),
    )?;
    let saved = result
        .lock()
        .unwrap()
        .take()
        .ok_or("window closed before capture")?;
    saved.map_err(Into::into)
}
