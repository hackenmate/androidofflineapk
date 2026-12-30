use super::*;
static COPYING: Mutex<()> = Mutex::new(());
pub(super) fn folder(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join("Biblioteca"))
}
pub(super) fn run(mut cmd: Command, seconds: u64) -> Result<String, String> {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = read_limited(child.stdout.take().ok_or("Salida no disponible")?);
    let stderr = read_limited(child.stderr.take().ok_or("Error no disponible")?);
    let start = Instant::now();
    loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            let out = stdout.join().unwrap_or_default();
            let err = stderr.join().unwrap_or_default();
            if !s.success() {
                return Err(format!(
                    "No se pudo completar la operación. {} {}",
                    String::from_utf8_lossy(&err)
                        .chars()
                        .take(200)
                        .collect::<String>(),
                    String::from_utf8_lossy(&out)
                        .chars()
                        .take(300)
                        .collect::<String>()
                ));
            }
            return Ok(String::from_utf8_lossy(&out).trim().to_owned());
        }
        if start.elapsed() > Duration::from_secs(seconds) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Tiempo de espera agotado.".into());
        }
        thread::sleep(Duration::from_millis(50));
    }
}
fn usb(app: &AppHandle, serial: &str) -> Result<PathBuf, String> {
    let path = engine_path(app)?;
    if !device::valid_serial(serial)
        || !list_devices(&path)?
            .iter()
            .any(|d| d.serial == serial && d.transport == "USB" && d.state == "device")
    {
        return Err("Conecta y autoriza el teléfono por USB.".into());
    }
    Ok(path)
}
fn adb(path: &Path, serial: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = command(path, "adb.exe")?;
    cmd.args(["-s", serial]).args(args);
    run(
        cmd,
        if args.first() == Some(&"pull") {
            1800
        } else {
            20
        },
    )
}
#[tauri::command]
pub async fn installed(app: AppHandle, serial: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = usb(&app, &serial)?;
        Ok(backup::packages(&adb(
            &path,
            &serial,
            &["shell", "pm", "list", "packages", "-3", "--user", "0"],
        )?))
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn import_game(
    app: AppHandle,
    serial: String,
    package: String,
    apk: bool,
    saves: bool,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = COPYING
            .try_lock()
            .map_err(|_| "Ya hay una copia en curso.")?;
        let path = usb(&app, &serial)?;
        backup::copy_game(&folder(&app)?, &package, apk, saves, |args| {
            adb(&path, &serial, args)
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
fn windows() -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
}
#[tauri::command]
pub fn open_library(app: AppHandle) -> Result<(), String> {
    let p = folder(&app)?;
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    Command::new(windows().join("explorer.exe"))
        .arg(p)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
pub async fn hardware() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(||{
        let mut cmd=command(&windows().join("System32/WindowsPowerShell/v1.0"),"powershell.exe")?;
        cmd.args(["-NoLogo","-NonInteractive","-NoProfile","-Command",r#"
[Console]::OutputEncoding=[Text.UTF8Encoding]::new()
$cpu=Get-CimInstance Win32_Processor | Select-Object -First 1
$pc=Get-CimInstance Win32_ComputerSystem
$gpu=@(Get-CimInstance Win32_VideoController)
$screen=$gpu | Where-Object CurrentHorizontalResolution | Select-Object -First 1
$drive=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($env:LOCALAPPDATA))
@{cpu=[string]$cpu.Name;threads=[Environment]::ProcessorCount;ram=[math]::Round($pc.TotalPhysicalMemory/1GB);gpu=($gpu.Name -join ' / ');hz=[int]$screen.CurrentRefreshRate;width=[int]$screen.CurrentHorizontalResolution;free=[math]::Floor($drive.AvailableFreeSpace/1GB)} | ConvertTo-Json -Compress
"#]);
        serde_json::from_str(&run(cmd,15)?).map_err(|e|e.to_string())
    }).await.map_err(|e|e.to_string())?
}
