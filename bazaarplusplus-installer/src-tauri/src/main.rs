// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    if let Some(status) = bppinstaller_lib::run_proton_replay_host(std::env::args_os().skip(1)) {
        std::process::exit(status);
    }

    if let Some(status) = bppinstaller_lib::run_headless(std::env::args_os().skip(1)) {
        std::process::exit(status);
    }
    bppinstaller_lib::run()
}
