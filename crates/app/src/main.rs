//! App Tauri (F1.6): hospeda o host do engine (thread 50 Hz + WebSocket +
//! Art-Net) e a UI React em processo único. O token de sessão é gerado aqui e
//! injetado na página antes do primeiro script (`window.__OPENLIGHTS__`).
//!
//! Uso: `openlights-app [--project arquivo.qxw] [--fixtures dir] [--fixtures-lib dir] [--scripts dir] [--artnet-interface IP] [--operate]`
//!
//! No bundle (release, aberto pelo Finder) sem `--project` o show é resolvido
//! nesta ordem: projeto lembrado em `state` → único `*.qxw` em `~/Documents` →
//! seletor nativo de arquivo. Cancelar o seletor sai limpo (código 0).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

use openlights_cli::{HostConfig, spawn_host};

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Arquivo de estado do `./openlights` (`project=`, `interface=`).
fn state_file() -> Option<PathBuf> {
    let home = home_dir()?;
    Some(if cfg!(target_os = "macos") {
        home.join("Library/Application Support/OpenLights/state")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
            .join("openlights/state")
    })
}

fn state_project(text: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.strip_prefix("project=").map(str::to_owned))
        .filter(|project| !project.is_empty())
}

fn remembered_project() -> Option<String> {
    state_file()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| state_project(&text))
}

/// Diretório do QLC+ do usuário (fixtures salvas / scripts Lua).
fn qlc_user_path(name: &str) -> Option<PathBuf> {
    let home = home_dir()?;
    Some(if cfg!(target_os = "macos") {
        home.join("Library/Application Support/QLC+").join(name)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
            .join("qlcplus")
            .join(name)
    })
}

/// Biblioteca padrão do QLC+ instalada (`.qxf` em subpastas por fabricante).
fn qlc_app_fixtures() -> Option<PathBuf> {
    let home = home_dir();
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

/// `tauri dev` não passa argumentos: abre o último projeto do `./openlights`
/// (mesmo arquivo de estado) ou o demo. Caminhos relativos do estado valem do repo.
#[cfg(debug_assertions)]
fn dev_project() -> String {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = remembered_project()
        .map(|project| {
            let path = Path::new(&project);
            if path.is_absolute() {
                path.to_owned()
            } else {
                repo.join(path)
            }
        })
        .filter(|project| project.is_file())
        .unwrap_or_else(|| repo.join("crates/engine/testdata/Legacy.qxw"))
        .display()
        .to_string();
    eprintln!("openlights-app: tauri dev · projeto {project}");
    project
}

/// Junta diretórios no formato do `--scripts` (separador do sistema). O cache
/// carrega na ordem; no mesmo nome declarado, o último diretório ganha.
fn script_dirs(dirs: &[PathBuf]) -> Option<String> {
    std::env::join_paths(dirs)
        .ok()
        .map(|paths| paths.to_string_lossy().into_owned())
}

/// Fixtures/scripts do `tauri dev`: biblioteca do QLC+ quando existir, senão o demo.
#[cfg(debug_assertions)]
fn dev_dirs() -> (Option<String>, Option<String>, Option<String>) {
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/testdata");
    let dir = |name: &str| {
        qlc_user_path(name)
            .filter(|path| path.is_dir())
            .unwrap_or_else(|| demo.clone())
            .display()
            .to_string()
    };
    let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../resources/rgbscripts");
    (
        Some(dir("Fixtures")),
        qlc_app_fixtures().map(|path| path.display().to_string()),
        script_dirs(&[bundled, PathBuf::from(dir("RGBScripts"))]),
    )
}

/// Diretório do executável: no bundle o cwd é `/`, então caminho relativo vale
/// de `Open Lights.app/Contents/MacOS`.
#[cfg(not(debug_assertions))]
fn executable_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// Único `.qxw` em `~/Documents` (nenhum ou mais de um = sem candidato).
#[cfg(not(debug_assertions))]
fn single_document_project() -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(home_dir()?.join("Documents"))
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("qxw"))
        })
        .collect();
    (found.len() == 1).then(|| found.remove(0))
}

/// Grava `project=` no estado preservando as outras chaves (mesmo formato do
/// `./openlights`). Sem arquivo de estado, não faz nada.
#[cfg(not(debug_assertions))]
fn remember_project(path: &Path) {
    let Some(state) = state_file() else { return };
    if let Some(dir) = state.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut lines: Vec<String> = std::fs::read_to_string(&state)
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.starts_with("project="))
        .map(str::to_owned)
        .collect();
    lines.push(format!("project={}", path.display()));
    let _ = std::fs::write(&state, format!("{}\n", lines.join("\n")));
}

/// Fixtures/scripts do bundle: destino do QLC+ do usuário (criado se faltar) e
/// a biblioteca padrão quando o `QLC+.app` estiver instalado. Os scripts
/// embutidos (`rgbscripts/` nos recursos do app) vêm primeiro; o usuário ganha.
#[cfg(not(debug_assertions))]
fn release_dirs(app: &tauri::AppHandle) -> (Option<String>, Option<String>, Option<String>) {
    use tauri::Manager;

    let Some(fixtures) = qlc_user_path("Fixtures") else {
        return (None, None, None);
    };
    let user_scripts = qlc_user_path("RGBScripts").unwrap_or_else(|| fixtures.clone());
    for dir in [&fixtures, &user_scripts] {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut scripts = Vec::new();
    if let Ok(resource) = app.path().resource_dir() {
        let bundled = resource.join("rgbscripts");
        if bundled.is_dir() {
            scripts.push(bundled);
        }
    }
    scripts.push(user_scripts);
    (
        Some(fixtures.display().to_string()),
        qlc_app_fixtures().map(|path| path.display().to_string()),
        script_dirs(&scripts),
    )
}

/// Resolve o projeto do bundle e só então sobe o engine + janela.
#[cfg(not(debug_assertions))]
fn launch_release(app: &tauri::AppHandle, args: &[String]) {
    use tauri_plugin_dialog::DialogExt;

    if let Some(project) = flag(args, "--project") {
        return start_engine(app, project, args);
    }
    let resolved = remembered_project()
        .map(|project| {
            let path = Path::new(&project);
            if path.is_absolute() {
                path.to_path_buf()
            } else {
                executable_dir().join(path)
            }
        })
        .filter(|project| project.is_file())
        .or_else(single_document_project);
    if let Some(project) = resolved {
        remember_project(&project);
        return start_engine(app, project.display().to_string(), args);
    }

    // Sem lembrete nem `.qxw` em ~/Documents: seletor nativo antes do engine.
    let handle = app.clone();
    let args = args.to_vec();
    app.dialog()
        .file()
        .add_filter("Open Lights", &["qxw"])
        .set_title("Abrir show")
        .pick_file(move |path| match path.and_then(|path| path.into_path().ok()) {
            Some(path) => {
                remember_project(&path);
                start_engine(&handle, path.display().to_string(), &args);
            }
            // Cancelar = sair limpo, sem janela.
            None => handle.exit(0),
        });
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

/// Erro fatal: no bundle o stderr do Finder é invisível, então mostra um
/// diálogo nativo e sai; no `tauri dev` o terminal basta.
fn fail(app: &tauri::AppHandle, error: &str) {
    eprintln!("openlights-app: {error}");
    #[cfg(debug_assertions)]
    {
        let _ = app;
        std::process::exit(1);
    }
    #[cfg(not(debug_assertions))]
    {
        use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
        let handle = app.clone();
        app.dialog()
            .message(format!("Não consegui abrir o show.\n\n{error}"))
            .title("Open Lights")
            .kind(MessageDialogKind::Error)
            .show(move |_| handle.exit(1));
    }
}

/// Valida/sobe o engine e só então cria a janela (falha vira diálogo).
fn start_engine(app: &tauri::AppHandle, project: String, args: &[String]) {
    #[cfg(debug_assertions)]
    let (fixtures, fixtures_lib, scripts) = {
        let (default_fixtures, default_lib, default_scripts) = dev_dirs();
        (
            flag(args, "--fixtures").or(default_fixtures),
            flag(args, "--fixtures-lib").or(default_lib),
            flag(args, "--scripts").or(default_scripts),
        )
    };
    #[cfg(not(debug_assertions))]
    let (fixtures, fixtures_lib, scripts) = {
        let (default_fixtures, default_lib, default_scripts) = release_dirs(app);
        (
            flag(args, "--fixtures").or(default_fixtures),
            flag(args, "--fixtures-lib").or(default_lib),
            flag(args, "--scripts").or(default_scripts),
        )
    };
    #[cfg(debug_assertions)]
    let commands_log = Some(
        std::env::temp_dir()
            .join("openlights-commands.jsonl")
            .display()
            .to_string(),
    );
    #[cfg(not(debug_assertions))]
    let commands_log = None;

    let token = session_token();
    let host = match spawn_host(HostConfig {
        project: project.clone(),
        fixtures_dir: fixtures,
        fixtures_lib,
        scripts_dir: scripts,
        port: 0, // porta efêmera: a UI recebe a porta real pelo init script
        token: token.clone(),
        operate: args.iter().any(|arg| arg == "--operate"),
        commands_log,
        artnet: openlights_cli::ArtNetOptions {
            interface_ip: flag(args, "--artnet-interface").and_then(|value| value.parse().ok()),
        },
    }) {
        Ok(host) => host,
        Err(error) => return fail(app, &error),
    };
    let port = host.port();
    eprintln!("{project}: engine em ws://127.0.0.1:{port}");

    let init_script = format!(
        "window.__OPENLIGHTS__ = {{ port: {port}, token: {}, project: {} }};",
        serde_json::to_string(&token).unwrap_or_default(),
        serde_json::to_string(&project).unwrap_or_default()
    );

    let window = tauri::WebviewWindowBuilder::new(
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
    .build();
    if let Err(error) = window {
        return fail(app, &error.to_string());
    }
    let _ = host; // o host vive até o processo encerrar
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    install_panic_backtrace();
    hold_app_nap_activity();
    install_signal_exit();

    let run = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            #[cfg(debug_assertions)]
            {
                let project = flag(&args, "--project").unwrap_or_else(dev_project);
                start_engine(app.handle(), project, &args);
            }
            #[cfg(not(debug_assertions))]
            launch_release(app.handle(), &args);
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = run {
        eprintln!("openlights-app: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_project_reads_the_last_written_line() {
        assert_eq!(
            state_project("interface=10.0.0.2\nproject=/tmp/show.qxw\n"),
            Some("/tmp/show.qxw".to_string())
        );
        assert_eq!(state_project("project=\n"), None);
        assert_eq!(state_project("interface=10.0.0.2\n"), None);
    }
}
