fn main() -> eframe::Result {
    if mtg_desktop::version_requested() {
        mtg_desktop::print_version();
        return Ok(());
    }
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let mut args = std::env::args().skip(1);
    let path = args.next();
    if args.next().is_some() || path.as_deref().is_some_and(|p| p.starts_with('-')) {
        eprintln!("usage: mtg-replay-viewer [RECORDING.json]");
        std::process::exit(1);
    }
    eframe::run_native(
        "Magic AI — Replay",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1440.0, 960.0])
                .with_min_inner_size([800.0, 600.0])
                .with_app_id("magic-ai-replay"),
            ..Default::default()
        },
        Box::new(move |cc| {
            mtg_desktop::ui::configure_local(&cc.egui_ctx);
            let mut app = mtg_desktop::ui::ReplayApp::default();
            if let Some(path) = path {
                app.open_path(path, &cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )
}
