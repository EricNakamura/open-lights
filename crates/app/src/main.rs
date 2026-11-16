//! App Tauri (F1.6): hospeda o host do engine (thread 50 Hz + WebSocket +
//! Art-Net) e a UI React em processo único. O token de sessão é gerado aqui e
//! injetado na página antes do primeiro script (`window.__OPENLIGHTS__`).
//!
//! Uso: `openlights-app [--project arquivo.qxw] [--fixtures dir] [--scripts dir] [--artnet-interface IP] [--operate]`

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use openlights_cli::{HostConfig, spawn_host};

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    hold_app_nap_activity();
    install_signal_exit();

    let Some(project) = flag(&args, "--project") else {
        eprintln!("openlights-app: falta --project arquivo.qxw");
        std::process::exit(2);
    };
    let token = session_token();
    let host = match spawn_host(HostConfig {
        project: project.clone(),
        fixtures_dir: flag(&args, "--fixtures"),
        scripts_dir: flag(&args, "--scripts"),
        port: 0, // porta efêmera: a UI recebe a porta real pelo init script
        token: token.clone(),
        operate: args.iter().any(|arg| arg == "--operate"),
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
        .setup(move |app| {
            tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("Open Lights")
            .inner_size(1440.0, 900.0)
            .min_inner_size(1024.0, 640.0)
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
