//! Nyx — a nocturne for omp. A native, cross-platform desktop client for oh-my-pi.
//!
//! One process: native window, native Rust backend, and the real `omp --mode rpc-ui` worker.
mod app;
mod backend;
mod config;
mod extras;
mod i18n;
mod integrations;
mod markdown;
mod omp;
mod omp_i18n;
mod overlays;
mod pages;
mod protocol;
mod settings;
mod syntax;
mod theme;
mod tray;
mod update;
mod widgets;
mod window_chrome;

use app::NyxApp;
use eframe::egui;
use std::sync::Arc;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return Ok(());
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("Nyx {APP_VERSION}");
        return Ok(());
    }
    for arg in &args {
        eprintln!("nyx: unknown argument `{arg}` (try --help)");
        std::process::exit(2);
    }

    let viewport = egui::ViewportBuilder::default()
        .with_title("Nyx")
        .with_app_id("Nyx")
        .with_decorations(false)
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1024.0, 700.0])
        .with_icon(Arc::new(make_icon()));

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Nyx",
        options,
        Box::new(|cc| Ok(Box::new(NyxApp::new(cc)))),
    )
}

fn print_help() {
    println!(
        "Nyx {APP_VERSION} — a nocturne for omp. A native, cross-platform GUI client for oh-my-pi.

USAGE:
    nyx

The window is the client: it launches `omp --mode rpc-ui` itself, reads omp's
settings from `omp config path` (normally ~/.omp/agent), and keeps Nyx
preferences in ~/.nyx/config.json. No local server or browser is involved.

OPTIONS:
    -h, --help      Show help
    -V, --version   Show version
"
    );
}

fn make_icon() -> egui::IconData {
    // The Night Iris mark lives in assets/logo.svg; the pre-rendered PNG is embedded so the
    // window icon and the in-app brand tile share one source of truth.
    let bytes = include_bytes!("../assets/icon.png");
    match image::load_from_memory(bytes) {
        Ok(img) => {
            let img = img.resize(128, 128, image::imageops::FilterType::Lanczos3).to_rgba8();
            egui::IconData { rgba: img.into_raw(), width: 128, height: 128 }
        }
        Err(_) => egui::IconData::default(),
    }
}
