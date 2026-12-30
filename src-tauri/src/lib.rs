mod virtual_core;
mod android_vm;
mod backup;
mod library;
mod device;
mod games;
use device::{Device, MirrorOptions};
use serde::Serialize;
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, State};

#[derive(Default)]
struct Session(Mutex<SessionData>);
#[derive(Default)]
struct SessionData {
    child: Option<Child>,
    serial: Option<String>,
    last_exit: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Engine {
    adb: bool,
    scrcpy: bool,
    detail: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MirrorStatus {
    running: bool,
    serial: Option<String>,
    last_exit: Option<String>,
}

fn engine_path(app: &AppHandle) -> Result<PathBuf, String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
        return Err("Este paquete nativo está preparado para Windows x64.".into());
    }
    #[cfg(target_os = "windows")]
    {
        let packaged = app
            .path()
            .resource_dir()
            .map_err(|e| e.to_string())?
            .join("resources")
            .join("engine");
        if packaged.join("adb.exe").is_file() {
            return Ok(packaged);
        }
        #[cfg(debug_assertions)]
        {
            let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("resources")
                .join("engine");
            if dev.join("adb.exe").is_file() {
                return Ok(dev);
            }
        }
        Ok(packaged)
    }
}

fn command(path: &Path, filename: &str) -> Result<Command, String> {
    let exe = path.join(filename);
    if !exe.is_file() {
        return Err(format!("Falta {filename} en el motor local."));
    }
    let mut cmd = Command::new(exe);
    cmd.current_dir(path).stdin(Stdio::null());
    // Keep ADB and scrcpy on the same bundled version; no shell and no user-defined executable.
    cmd.env("ADB", path.join("adb.exe"));
    cmd.env_remove("ADB_SERVER_SOCKET");
    cmd.env_remove("ANDROID_ADB_SERVER_PORT");
    cmd.env_remove("ANDROID_SERIAL");
    cmd.env_remove("SCRCPY_SERVER_PATH");
    cmd.env_remove("ADB_SERVER_PORT");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    Ok(cmd)
}
fn read_limited<T: Read + Send + 'static>(stream: T) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut reader = stream;
        let mut result = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            let remaining = 65536usize.saturating_sub(result.len());
            result.extend_from_slice(&buf[..n.min(remaining)]);
        }
        result
    })
}
fn list_devices(path: &Path) -> Result<Vec<Device>, String> {
    let mut child = command(path, "adb.exe")?
        .args(["devices", "-l"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("No se pudo ejecutar ADB: {e}"))?;
    let out = read_limited(child.stdout.take().ok_or("Salida ADB no disponible")?);
    let err = read_limited(child.stderr.take().ok_or("Salida de error no disponible")?);
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() < Duration::from_secs(8) => {
                thread::sleep(Duration::from_millis(50))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(
                    "ADB no respondió en 8 segundos. Revisa el cable y vuelve a intentar.".into(),
                );
            }
        }
    };
    let bytes = out.join().map_err(|_| "No se pudo leer ADB")?;
    let errors = err.join().unwrap_or_default();
    if !status.success() {
        return Err(format!(
            "ADB falló ({}): {}",
            status,
            String::from_utf8_lossy(&errors)
                .chars()
                .take(300)
                .collect::<String>()
        ));
    }
    Ok(device::parse_devices(&String::from_utf8_lossy(&bytes)))
}

#[tauri::command]
fn engine_status(app: AppHandle) -> Engine {
    match engine_path(&app) {
        Ok(path) => {
            let adb = path.join("adb.exe").is_file();
            let scrcpy = path.join("scrcpy.exe").is_file() && path.join("scrcpy-server").is_file();
            Engine {
                adb,
                scrcpy,
                detail: if adb && scrcpy {
                    "Motor local encontrado (scrcpy 5.2)".into()
                } else {
                    "Faltan componentes del motor local. Reinstala el paquete oficial.".into()
                },
            }
        }
        Err(detail) => Engine {
            adb: false,
            scrcpy: false,
            detail,
        },
    }
}
#[tauri::command]
async fn scan_devices(app: AppHandle) -> Result<Vec<Device>, String> {
    tauri::async_runtime::spawn_blocking(move || list_devices(&engine_path(&app)?))
        .await
        .map_err(|e| e.to_string())?
}

fn update_status(data: &mut SessionData) -> Result<MirrorStatus, String> {
    if let Some(child) = data.child.as_mut() {
        if let Some(exit) = child.try_wait().map_err(|e| e.to_string())? {
            data.last_exit = Some(if exit.success() {
                "Sesión cerrada".into()
            } else {
                format!("scrcpy terminó: {exit}. Revisa la autorización, cable o compatibilidad.")
            });
            data.child = None;
            data.serial = None;
        }
    }
    Ok(MirrorStatus {
        running: data.child.is_some(),
        serial: data.serial.clone(),
        last_exit: data.last_exit.clone(),
    })
}
#[tauri::command]
fn mirror_status(session: State<'_, Session>) -> Result<MirrorStatus, String> {
    let mut data = session
        .0
        .lock()
        .map_err(|_| "Estado de sesión no disponible")?;
    update_status(&mut data)
}
#[tauri::command]
async fn start_mirror(app: AppHandle, options: MirrorOptions) -> Result<MirrorStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let args = device::mirror_args(&options)?;
        let path = engine_path(&app)?;
        let devices = list_devices(&path)?;
        if !devices
            .iter()
            .any(|d| d.serial == options.serial && d.state == "device")
        {
            return Err("El dispositivo no está autorizado o se desconectó.".into());
        }
        let state = app.state::<Session>();
        let mut data = state
            .0
            .lock()
            .map_err(|_| "Estado de sesión no disponible")?;
        if update_status(&mut data)?.running {
            return Err("Ya hay una sesión activa. Ciérrala primero.".into());
        }
        let child = command(&path, "scrcpy.exe")?
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("No se pudo abrir scrcpy: {e}"))?;
        let pid = child.id();
        data.child = Some(child);
        data.serial = Some(options.serial.clone());
        #[cfg(windows)]
        if options.mode == "tap" {
            games::listen(app.clone(), pid, path, options);
        }
        data.last_exit = None;
        update_status(&mut data)
    })
    .await
    .map_err(|e| e.to_string())?
}
fn stop(data: &mut SessionData) -> Result<MirrorStatus, String> {
    update_status(data)?;
    if let Some(child) = data.child.as_mut() {
        if let Err(e) = child.kill() {
            if child.try_wait().map_err(|e| e.to_string())?.is_none() {
                return Err(format!("No se pudo cerrar la sesión: {e}"));
            }
        }
        child.wait().map_err(|e| e.to_string())?;
    }
    data.child = None;
    data.serial = None;
    data.last_exit = Some("Sesión cerrada".into());
    update_status(data)
}
#[tauri::command]
fn stop_mirror(session: State<'_, Session>) -> Result<MirrorStatus, String> {
    let mut data = session
        .0
        .lock()
        .map_err(|_| "Estado de sesión no disponible")?;
    stop(&mut data)
}

pub fn run() {
    tauri::Builder::default()
        .manage(Session::default())
        .invoke_handler(tauri::generate_handler![
            engine_status,
            scan_devices,
            mirror_status,
            start_mirror,
            stop_mirror,
            library::hardware,
            library::installed,
            library::import_game,
            library::open_library,
            android_vm::vm_status,
            android_vm::vm_boot,
            android_vm::vm_game
        ])
        .build(tauri::generate_context!())
        .expect("No se pudo iniciar AndroidLink")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                let state = app.state::<Session>();
                if let Ok(mut data) = state.0.lock() {
                    let _ = stop(&mut data);
                };
            }
        });
}

