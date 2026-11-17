//! Headless, killable desktop backend. Never creates windows or global input.
fn main() {
    if mtg_desktop::worker_process::child_main().is_err() {
        std::process::exit(1);
    }
}
