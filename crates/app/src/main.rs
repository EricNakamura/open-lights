//! App Tauri (F1.6): hospeda o host do engine (thread 50 Hz + WebSocket +
//! Art-Net) e a UI React em processo único. O token de sessão é gerado aqui e
//! injetado na página antes do primeiro script (`window.__OPENLIGHTS__`).
//!
//! Uso: `openlights-app [--project arquivo.qxw] [--fixtures dir] [--fixtures-lib dir] [--scripts dir] [--artnet-interface IP] [--operate]`

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use openlights_cli::{HostConfig, spawn_host};

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

/// `tauri dev` não passa argumentos: abre o último projeto do `./openlights`
/// (mesmo arquivo de estado) ou o demo. Caminhos relativos do estado valem do repo.
#[cfg(debug_assertions)]
fn dev_project() -> String {
    use std::path::{Path, PathBuf};

    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let state = std::env::var_os("HOME").map(|home| {
        let home = PathBuf::from(home);
        if cfg!(target_os = "macos") {
            home.join("Library/Application Support/OpenLights/state")
        } else {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".config"))
                .join("openlights/state")
        }
    });
    let remembered = state
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("project=").map(str::to_owned))
        })
        .map(|project| {
            let path = Path::new(&project);
            if path.is_absolute() {
                path.to_owned()
            } else {
                repo.join(path)
            }
        })
        .filter(|project| project.is_file());

    let project = remembered
        .unwrap_or_else(|| repo.join("crates/engine/testdata/Legacy.qxw"))
        .display()
        .to_string();
    eprintln!("openlights-app: tauri dev · projeto {project}");
    project
}

/// Biblioteca padrão do QLC+ instalada (`.qxf` em subpastas por fabricante).
#[cfg(debug_assertions)]
fn qlc_app_fixtures() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;

    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut candidates = Vec::new();
    if let Some(dir) = std::env::var_os("QLC_FIXTURES_LIB") {
        candidates.push(PathBuf::from(dir));
    }
    if let Some(home) = &home {
        candidates.push(home.join("QLC+.app/Contents/Resources/Fixtures"));
        candidates.push(home.join("Applications/QLC+.app/Contents/Resources/Fixtures"));
    }
    candidates.push(PathBuf::from(
        "/Applications/QLC+.app/Contents/Resources/Fixtures",
    ));
    candidates.into_iter().find(|path| path.is_dir())
}

/// Fixtures/scripts do `tauri dev`: biblioteca do QLC+ quando existir, senão o demo.
#[cfg(debug_assertions)]
fn dev_dirs() -> (Option<String>, Option<String>, Option<String>) {
    use std::path::PathBuf;

    let qlc = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support/QLC+"));
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/testdata");
    let dir = |name: &str| {
        qlc.as_ref()
            .map(|qlc| qlc.join(name))
            .filter(|path| path.is_dir())
            .unwrap_or_else(|| demo.clone())
            .display()
            .to_string()
    };
    (
        Some(dir("Fixtures")),
        qlc_app_fixtures().map(|path| path.display().to_string()),
        Some(dir("RGBScripts")),
    )
}

/// Token de sessão local: 128 bits do relógio + pid (loopback, 1 operador).
fn session_token() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{:016x}{:08x}", nanos, std::process::id())
}

/// App Nap: segura uma activity `userInitiated` enquanto o app viver (o engine
/// tem deadline de 20 ms; sem isto o macOS coalesce os timers em background).
#[cfg(target_os = "macos")]
fn hold_app_nap_activity() {
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

    let process_info = NSProcessInfo::processInfo();
    let reason = NSString::from_str("openlights engine tick");
    let options = NSActivityOptions::UserInitiatedAllowingIdleSystemSleep;
    let activity = process_info.beginActivityWithOptions_reason(options, &reason);
    // Mantém viva pelo tempo de vida do processo (sem `Drop` no fim do main).
    std::mem::forget(activity);
}

#[cfg(not(target_os = "macos"))]
fn hold_app_nap_activity() {}

/// Ctrl+C / SIGTERM encerram o processo: o run loop do Tauri (Cocoa) não sai
/// sozinho com SIGINT, e sem isto `./openlights stop` só resolveria com SIGKILL.
#[cfg(unix)]
fn install_signal_exit() {
    extern "C" fn exit(_signal: libc::c_int) {
        std::process::exit(0);
    }
    // SAFETY: `signal` com um handler que só chama `exit` (o processo termina
    // por inteiro — o engine vive na thread própria e morre junto).
    unsafe {
        libc::signal(libc::SIGINT, exit as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, exit as *const () as libc::sighandler_t);
    }
}

#[cfg(not(unix))]
fn install_signal_exit() {}

/// Em debug (`tauri dev`), um panic sai com backtrace mesmo sem `RUST_BACKTRACE`.
#[cfg(debug_assertions)]
fn install_panic_backtrace() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("openlights: panic: {info}");
        eprintln!("{}", std::backtrace::Backtrace::force_capture());
    }));
}

#[cfg(not(debug_assertions))]
fn install_panic_backtrace() {}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    install_panic_backtrace();
    hold_app_nap_activity();
    install_signal_exit();

    let project = match flag(&args, "--project") {
        Some(project) => project,
        #[cfg(debug_assertions)]
        None => dev_project(),
        #[cfg(not(debug_assertions))]
        None => {
            eprintln!("openlights-app: falta --project arquivo.qxw");
            std::process::exit(2);
        }
    };
    #[cfg(debug_assertions)]
    let (fixtures, fixtures_lib, scripts) = {
        let (default_fixtures, default_lib, default_scripts) = dev_dirs();
        (
            flag(&args, "--fixtures").or(default_fixtures),
            flag(&args, "--fixtures-lib").or(default_lib),
            flag(&args, "--scripts").or(default_scripts),
        )
    };
    #[cfg(not(debug_assertions))]
    let (fixtures, fixtures_lib, scripts) = (
        flag(&args, "--fixtures"),
        flag(&args, "--fixtures-lib"),
        flag(&args, "--scripts"),
    );
    let token = session_token();
    let host = match spawn_host(HostConfig {
        project: project.clone(),
        fixtures_dir: fixtures,
        fixtures_lib,
        scripts_dir: scripts,
        port: 0, // porta efêmera: a UI recebe a porta real pelo init script
        token: token.clone(),
        operate: args.iter().any(|arg| arg == "--operate"),
        #[cfg(debug_assertions)]
        commands_log: Some(
            std::env::temp_dir()
                .join("openlights-commands.jsonl")
                .display()
                .to_string(),
        ),
        #[cfg(not(debug_assertions))]
        commands_log: None,
        artnet: openlights_cli::ArtNetOptions {
            interface_ip: flag(&args, "--artnet-interface").and_then(|value| value.parse().ok()),
        },
    }) {
        Ok(host) => host,
        Err(error) => {
            eprintln!("openlights-app: {error}");
            std::process::exit(1);
        }
    };
    let port = host.port();
    eprintln!("{project}: engine em ws://127.0.0.1:{port}");

    let init_script = format!(
        "window.__OPENLIGHTS__ = {{ port: {port}, token: {}, project: {} }};",
        serde_json::to_string(&token).unwrap_or_default(),
        serde_json::to_string(&project).unwrap_or_default()
    );

    let run = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("Open Lights")
            .inner_size(1440.0, 900.0)
            .min_inner_size(1024.0, 640.0)
            // O handler de drag-drop do Tauri (arquivos do SO) substitui o do
            // WKWebView/WebView2 e **engole o drag-and-drop HTML5** do console
            // (célula/grupo/paleta → fader). O app não usa drop de arquivos
            // (a Library usa o seletor nativo), então o handler sai de cena.
            .disable_drag_drop_handler()
            .initialization_script(&init_script)
            .build()?;
            Ok(())
        })
        .run(tauri::generate_context!());
    let _ = host; // o host vive até o processo encerrar
    if let Err(error) = run {
        eprintln!("openlights-app: {error}");
        std::process::exit(1);
    }
}
