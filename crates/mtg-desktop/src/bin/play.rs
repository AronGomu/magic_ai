fn main() -> eframe::Result {
    if mtg_desktop::version_requested() {
        mtg_desktop::print_version();
        return Ok(());
    }
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let initial = if args.is_empty() {
        None
    } else {
        let [mode, path, human] = args.as_slice() else {
            usage()
        };
        if mode != "--development" {
            usage();
        }
        let human = match human.as_str() {
            "one" => mtg_core::Player::One,
            "two" => mtg_core::Player::Two,
            _ => usage(),
        };
        let config = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
            .unwrap_or_else(|e| {
                eprintln!("Cannot load development match {path}: {e}");
                std::process::exit(1)
            });
        Some((config, human))
    };
    eframe::run_native(
        "Magic AI — Play",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1500.0, 960.0])
                .with_min_inner_size([800.0, 600.0])
                .with_app_id("magic-ai-play"),
            ..Default::default()
        },
        Box::new(move |cc| {
            mtg_desktop::ui::configure_local(&cc.egui_ctx);
            let app = match initial {
                Some((config, human)) => {
                    mtg_desktop::client::ClientApp::development(config, human, &cc.egui_ctx)
                }
                None => mtg_desktop::client::ClientApp::default(),
            };
            Ok(Box::new(app))
        }),
    )
}
fn usage() -> ! {
    eprintln!("usage: mtg-play [--development MATCH_CONFIG.json one|two]");
    std::process::exit(1)
}
