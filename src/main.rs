#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod clipboard;
mod config;
mod crypto;
mod journal;
mod platform;
mod ui;
mod vault;

fn self_test(mut protections: Vec<platform::Protection>) -> i32 {
    use platform::State;
    platform::attach_console();
    let vault = match vault::Vault::new(4) {
        Ok(v) => v,
        Err(e) => {
            println!("FAIL  secure memory: {e}");
            return 1;
        }
    };
    let tests = crypto::self_tests(&vault);
    protections.extend(app::memory_protections(&vault));
    println!("DMR Key Generation Console {} self-test", env!("CARGO_PKG_VERSION"));
    println!(
        "{}

SELF-TESTS",
        platform::os_name()
    );
    for t in &tests {
        println!("  {:<6}  {:<26}  {}", if t.passed { "PASS" } else { "FAIL" }, t.name, t.detail);
    }
    println!(
        "
PROCESS PROTECTIONS"
    );
    for p in &protections {
        let s = match p.state {
            State::Active => "ACTIVE",
            State::Partial => "PART",
            State::Unavailable => "N/A",
            State::Failed => "FAILED",
        };
        println!("  {s:<6}  {:<26}  {}", p.name, p.detail);
    }
    let ok = tests.iter().all(|t| t.passed) && protections.iter().all(|p| p.state != State::Failed);
    println!(
        "
RESULT: {}",
        if ok { "PASS" } else { "FAIL" }
    );
    if ok { 0 } else { 1 }
}

fn main() -> eframe::Result<()> {
    let protections = platform::harden_process();
    let opts = match config::parse_args() {
        Ok(o) => o,
        Err(e) => {
            platform::attach_console();
            if !e.is_empty() {
                eprintln!("error: {e}\n");
            }
            eprintln!("{}", config::USAGE);
            std::process::exit(2);
        }
    };

    if opts.self_test {
        std::process::exit(self_test(protections));
    }

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("DMR Key Generation Console")
            .with_app_id("dmr-key-console")
            .with_inner_size([1320.0, 860.0])
            .with_min_inner_size([1100.0, 700.0])
            .with_icon(icon),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native("DMR Key Generation Console", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, opts, protections)))))
}
