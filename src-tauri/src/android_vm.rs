use super::*;
use library::{folder, run};
use virtual_core as core_vm;
static VM: Mutex<()> = Mutex::new(());
fn sdk() -> Option<PathBuf> {
    [
        std::env::var_os("ANDROID_HOME").map(PathBuf::from),
        std::env::var_os("ANDROID_SDK_ROOT").map(PathBuf::from),
        std::env::var_os("LOCALAPPDATA").map(|v| PathBuf::from(v).join("Android/Sdk")),
    ]
    .into_iter()
    .flatten()
    .find(|d| d.is_absolute() && d.join("emulator/emulator.exe").is_file())
}
fn profiles(path: &Path) -> Result<Vec<String>, String> {
    let mut cmd = command(&path.join("emulator"), "emulator.exe")?;
    cmd.arg("-list-avds");
    Ok(run(cmd, 20)?
        .lines()
        .map(str::trim)
        .filter(|n| core_vm::avd_name(n))
        .map(str::to_owned)
        .collect())
}
fn call(path: &Path, serial: &str, args: &[&str]) -> Result<String, String> {
    if !core_vm::emulator(serial) {
        return Err("Destino no virtual".into());
    }
    let mut c = command(path, "adb.exe")?;
    c.args(["-s", serial]).args(args);
    run(
        c,
        match args.first().copied() {
            Some("install" | "install-multiple" | "push") => 900,
            Some("shell") => 60,
            _ => 10,
        },
    )
}
fn find(path: &Path, name: &str) -> Result<Option<String>, String> {
    for d in list_devices(path)? {
        if !core_vm::emulator(&d.serial) || d.state != "device" {
            continue;
        }
        if core_vm::ready(&d.serial, name, &mut |a| call(path, &d.serial, a)).is_ok() {
            return Ok(Some(d.serial));
        }
    }
    Ok(None)
}
#[tauri::command]
pub async fn vm_status(app: AppHandle) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move||{
 let root=folder(&app)?;
 let mut games=Vec::new();let mut invalid=0;
 if root.exists(){
 for e in std::fs::read_dir(&root).map_err(|e|e.to_string())?.flatten(){
 let tag=e.file_name().to_string_lossy().into_owned();
 if tag.starts_with('.')||!e.path().is_dir(){continue}
 if let Ok(g)=core_vm::game(&root,&tag){games.push(serde_json::json!({"tag":tag,"id":g.id,"count":g.apks.len(),"saves":g.saves.len()}))}else{invalid+=1}
 }}
 let path=sdk();
 let avds=if let Some(p)=&path{profiles(p)?}else{vec![]};
 Ok(serde_json::json!({"sdk":path.is_some(),"avds":avds,"games":games,"invalid":invalid}))
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn vm_boot(app: AppHandle, name: String, memory: u32) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move||{
 let _guard=VM.try_lock().map_err(|_|"Hay una operación virtual en curso.")?;
 let sdk=sdk().ok_or("Instala Android Emulator desde Android Studio.")?;
 if !profiles(&sdk)?.contains(&name)||![2048,3072,4096].contains(&memory){return Err("Perfil virtual desconocido.".into())}
 let path=engine_path(&app)?;
 if find(&path,&name)?.is_some(){return Ok(format!("{name} ya está activo."))}
 let mut cmd=command(&sdk.join("emulator"),"emulator.exe")?;
 cmd.env_remove("ADB");
 cmd.args(["-avd",&name,"-gpu","auto","-memory",&memory.to_string(),"-no-boot-anim"]).stdout(Stdio::null()).stderr(Stdio::null());
 let mut child=cmd.spawn().map_err(|e|e.to_string())?;
 let start=Instant::now();
 while start.elapsed()<Duration::from_secs(240){
 thread::sleep(Duration::from_secs(3));
 if let Ok(Some(_))=find(&path,&name){thread::spawn(move||{let _=child.wait();});return Ok(format!("{name} está listo."))}
 if child.try_wait().ok().flatten().is_some(){return Err("El emulador se cerró. Revisa el AVD, la aceleración de Windows y la memoria en Android Studio.".into())}
 }
 thread::spawn(move||{let _=child.wait();});
 Err("El inicio tarda más de lo esperado. Cuando aparezca el escritorio Android, vuelve a comprobar.".into())
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn vm_game(
    app: AppHandle,
    name: String,
    tag: String,
    restore: bool,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = VM
            .try_lock()
            .map_err(|_| "Hay una operación virtual en curso.")?;
        let path = engine_path(&app)?;
        let game = core_vm::game(&folder(&app)?, &tag)?;
        let serial = find(&path, &name)?.ok_or(
            "Inicia el dispositivo virtual seleccionado y espera a que termine de arrancar.",
        )?;
        let mut adb = |a: &[&str]| call(&path, &serial, a);
        core_vm::ready(&serial, &name, &mut adb)?;
        let r = if restore {
            core_vm::restore(&game, &mut adb)
        } else {
            core_vm::play(&game, &mut adb)
        };
        r.map_err(|e| {
            if e.contains("NO_MATCHING_ABIS") {
                "Arquitectura incompatible. El APK de tu teléfono no admite esta imagen de Android."
                    .into()
            } else {
                e
            }
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
