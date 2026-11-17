//! Application-local lifecycle probe. Run ONLY via tools/u02_isolated_window.py.
//! No global input: capture a real human-choice viewport, cancel, capture the
//! cleared view after the child is reaped, then close this isolated window.
use eframe::{egui, icon_data::IconDataExt};
use mtg_desktop::{live::State, play::PlayApp};
use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
struct Probe {
    app: PlayApp,
    output: PathBuf,
    phase: Arc<Mutex<u8>>,
    errors: Arc<Mutex<Vec<String>>>,
    started: Instant,
}
impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.app.show(ui);
        if self.started.elapsed() > Duration::from_secs(20) {
            self.errors
                .lock()
                .unwrap()
                .push("native lifecycle probe timed out".into());
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let phase = *self.phase.lock().unwrap();
        let capture = match phase {
            0 if self.app.update().state == State::Running
                && self.app.update().frame.as_ref().is_some_and(|f| {
                    matches!(
                        f.status,
                        mtg_runner::session::Status::Decision {
                            control: mtg_runner::session::Control::Human,
                            ..
                        }
                    )
                }) =>
            {
                Some(("human-choice.png", 2))
            }
            2 => {
                self.app.cancel();
                *self.phase.lock().unwrap() = 3;
                None
            }
            3 if self.app.is_stopped() => {
                assert_eq!(self.app.update().state, State::Cancelled);
                assert!(self.app.update().frame.is_none());
                assert!(!self.app.is_busy());
                assert!(
                    self.app.update().saved.is_none(),
                    "probe must not export a match"
                );
                Some(("cancelled-reaped.png", 5))
            }
            5 => {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                None
            }
            _ => None,
        };
        if let Some((name, next)) = capture {
            *self.phase.lock().unwrap() = 1;
            let phase = self.phase.clone();
            let errors = self.errors.clone();
            let output = self.output.join(name);
            ui.ctx().request_screenshot(move |image| {
                let icon = egui::IconData {
                    rgba: image.as_raw().to_vec(),
                    width: image.size[0] as u32,
                    height: image.size[1] as u32,
                };
                let result = icon.to_png_bytes().and_then(|bytes| {
                    std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(output)
                        .and_then(|mut file| file.write_all(&bytes))
                        .map_err(|e| e.to_string())
                });
                if let Err(error) = result {
                    errors.lock().unwrap().push(error);
                }
                *phase.lock().unwrap() = next;
            });
        }
        ui.ctx().request_repaint_after(Duration::from_millis(10));
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    // The runner sets this only after creating/authenticating its own Xvfb.
    if !matches!(
        std::env::var("MAGIC_U02_ISOLATED_PROBE").as_deref(),
        Ok("private-xvfb")
    ) {
        return Err("use tools/u02_isolated_window.py; host display execution is forbidden".into());
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: u02_window_smoke CONFIG FRESH_OUTPUT_DIR".into());
    }
    let config = serde_json::from_str(&std::fs::read_to_string(&args[0])?)?;
    let output = PathBuf::from(&args[1]);
    std::fs::create_dir(&output)?;
    let phase = Arc::new(Mutex::new(0));
    let finished = phase.clone();
    let errors = Arc::new(Mutex::new(Vec::new()));
    let result = errors.clone();
    eframe::run_native(
        "U02 isolated lifecycle probe",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            mtg_desktop::ui::configure(&cc.egui_ctx);
            Ok(Box::new(Probe {
                app: PlayApp::development(config, mtg_core::Player::One, &cc.egui_ctx),
                output,
                phase,
                errors,
                started: Instant::now(),
            }))
        }),
    )?;
    let phase = *finished.lock().unwrap();
    let errors = result.lock().unwrap().clone();
    if phase != 5 || !errors.is_empty() {
        return Err(format!("probe incomplete: {errors:?}").into());
    }
    Ok(())
}
