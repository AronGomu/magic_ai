//! Capture a real native viewport, then close only this probe window.
use eframe::{egui, icon_data::IconDataExt};
use mtg_desktop::{
    replay::load_development,
    ui::{ReplayApp, configure},
};
use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
};

type CaptureResult = Arc<Mutex<Option<Result<(), String>>>>;
struct Probe {
    app: ReplayApp,
    output: PathBuf,
    passes: u8,
    result: CaptureResult,
}
impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.show(ui);
        self.passes = self.passes.saturating_add(1);
        if self.passes == 3 {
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
        } else if self.passes < 3 {
            ui.ctx().request_repaint();
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        return Err("usage: replay_window_smoke RECORDING FRAME OUTPUT.png".into());
    }
    let output = PathBuf::from(&args[2]);
    if output.exists() {
        return Err("use a new screenshot path".into());
    }
    let mut replay = load_development(&std::fs::read_to_string(&args[0])?)?;
    replay.seek(args[1].parse()?)?;
    let result: CaptureResult = Arc::new(Mutex::new(None));
    let app = Probe {
        app: ReplayApp::from_replay(replay, "Featured Legacy replay"),
        output,
        passes: 0,
        result: result.clone(),
    };
    eframe::run_native(
        "Magic AI — Replay",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1440.0, 960.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            configure(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )?;
    let captured = result
        .lock()
        .unwrap()
        .take()
        .ok_or("window closed before capture")?;
    captured.map_err(Into::into)
}
