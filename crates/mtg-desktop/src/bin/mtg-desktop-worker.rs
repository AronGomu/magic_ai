//! Headless, killable desktop backend. Never creates windows or global input.
fn main() {
    if mtg_desktop::version_requested() {
        mtg_desktop::print_version();
        return;
    }
    if let Err(error) = mtg_desktop::worker_process::child_main() {
        eprintln!("Desktop worker: {error}. Start it through mtg-play or mtg-replay-viewer.");
        std::process::exit(1);
    }
}
