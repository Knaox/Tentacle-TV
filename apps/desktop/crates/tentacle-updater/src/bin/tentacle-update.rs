//! `tentacle-update` — l'assistant de remplacement du bureau (`tentacle_updater::helper`).

fn main() {
    let argv: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    std::process::exit(tentacle_updater::helper::run(&argv));
}
