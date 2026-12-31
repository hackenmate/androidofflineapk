use crate::backup::valid;
use std::{
    fs,
    path::{Path, PathBuf},
};
type R<T> = Result<T, String>;
pub type Adb<'a> = dyn FnMut(&[&str]) -> R<String> + 'a;
pub fn avd_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
pub fn emulator(s: &str) -> bool {
    s.strip_prefix("emulator-").is_some_and(|p| {
        p.len() == 4
            && p.parse::<u16>()
                .is_ok_and(|v| (5554..=5682).contains(&v) && v % 2 == 0)
    })
}
pub fn ready(serial: &str, name: &str, adb: &mut Adb) -> R<()> {
    if !emulator(serial) || !avd_name(name) {
        return Err("Selecciona un dispositivo virtual local.".into());
    }
    if adb(&["emu", "avd", "name"])?.lines().next().map(str::trim) != Some(name) {
        return Err("El emulador seleccionado no coincide.".into());
    }
    if adb(&["shell", "getprop", "sys.boot_completed"])?.trim() != "1" {
        return Err("Android aún está iniciando.".into());
    }
    Ok(())
}
pub struct Game {
    pub id: String,
    pub apks: Vec<PathBuf>,
    pub saves: Vec<(PathBuf, String)>,
}
fn plain(path: &Path, dir: bool) -> bool {
    let Ok(m) = fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !m.is_symlink()
        && if dir {
            m.is_dir()
        } else {
            m.is_file() && m.len() > 0
        }
}
fn verify_dir(p: &Path, depth: u32) -> R<()> {
    if depth > 64 || !plain(p, true) {
        return Err("Carpeta de partidas insegura.".into());
    }
    for entry in fs::read_dir(p).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            verify_dir(&path, depth + 1)?
        } else if fs::symlink_metadata(&path)
            .map_err(|e| e.to_string())?
            .file_type()
            .is_symlink()
        {
            return Err("Enlace no admitido".into());
        }
    }
    Ok(())
}
pub fn game(root: &Path, tag: &str) -> R<Game> {
    let (id, stamp) = tag.rsplit_once('-').ok_or("Copia no válida")?;
    if !valid(id) || stamp.is_empty() || !stamp.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Nombre de copia inválido".into());
    }
    let dir = root.join(tag);
    let manifest = dir.join("inventario.txt");
    if !plain(&dir, true)
        || !plain(&manifest, false)
        || fs::metadata(&manifest).map_err(|e| e.to_string())?.len() > 65536
    {
        return Err("Inventario no disponible".into());
    }
    let text = fs::read_to_string(manifest).map_err(|e| e.to_string())?;
    if text.lines().next() != Some(id) {
        return Err("El inventario no corresponde al juego.".into());
    }
    let mut apks = vec![];
    let mut saves = vec![];
    for line in text.lines() {
        let Some((file, _)) = line.split_once(" ← ") else {
            continue;
        };
        if let Some(n) = file.strip_prefix("partidas-") {
            let idx = n
                .parse::<usize>()
                .map_err(|_| "Índice de partida incorrecto")?;
            let dest = if id == "com.mojang.minecraftpe" {
                [
                    "Android/data/com.mojang.minecraftpe/files/games/com.mojang/minecraftWorlds",
                    "games/com.mojang/minecraftWorlds",
                ]
                .get(idx)
                .ok_or("Mundo no compatible")?
                .to_string()
            } else {
                format!(
                    "Android/data/{id}/files/{}",
                    ["saves", "Saves", "Saved/SaveGames"]
                        .get(idx)
                        .ok_or("Carpeta no compatible")?
                )
            };
            saves.push((
                dir.join(format!("partidas-{idx}")),
                format!("/sdcard/{dest}"),
            ));
        } else {
            if file != "base.apk"
                && !file
                    .strip_prefix("split-")
                    .and_then(|v| v.strip_suffix(".apk"))
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err("Componente desconocido".into());
            }
            let p = dir.join(file);
            if !plain(&p, false) || apks.contains(&p) || apks.len() >= 256 {
                return Err("Copia de APK incompleta".into());
            }
            apks.push(p)
        }
    }
    apks.sort();
    if !apks.is_empty() && !apks[0].ends_with("base.apk") {
        return Err("Falta base.apk".into());
    }
    Ok(Game {
        id: id.into(),
        apks,
        saves,
    })
}
fn installed(id: &str, adb: &mut Adb) -> R<bool> {
    Ok(
        adb(&["shell", "pm", "list", "packages", "--user", "0", id])?
            .lines()
            .any(|l| l.trim().strip_prefix("package:") == Some(id)),
    )
}
pub fn play(g: &Game, adb: &mut Adb) -> R<String> {
    if !installed(&g.id, adb)? {
        if g.apks.is_empty() {
            return Err("Solo hay partidas. Instala el juego en el dispositivo virtual.".into());
        }
        let mut args = vec![if g.apks.len() == 1 {
            "install"
        } else {
            "install-multiple"
        }];
        for path in &g.apks {
            args.push(path.to_str().ok_or("Ruta inválida")?)
        }
        let out = adb(&args)?;
        if !out.contains("Success") || !installed(&g.id, adb)? {
            return Err("Android no confirmó la instalación. Comprueba arquitectura, versión y componentes.".into());
        }
    }
    let resolved = adb(&[
        "shell", "cmd", "package", "resolve-activity", "--brief", "--user", "0",
        "-a", "android.intent.action.MAIN", "-c", "android.intent.category.LAUNCHER",
        "-p", &g.id,
    ])?;
    let component = resolved.lines().map(str::trim).find(|line| {
        line.split_once('/').is_some_and(|(pkg, class)| {
            pkg == g.id && !class.is_empty() && class.bytes().all(|b|
                b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'
        "shell",
        "am",
        "start",
        "-W",
        "-a",
        "android.intent.action.MAIN",
        "-c",
        "android.intent.category.LAUNCHER",
        "--user", "0",
        "-n", &escaped,
    ])?;
    if !res.lines().any(|l| l.trim() == "Status: ok") {
        return Err(format!("Android no confirmó el inicio de {component}. {res}"));
    }
    Ok(format!(
        "Android inició {}. Comprueba la ventana del emulador.",
        g.id
    ))
}
pub fn restore(g: &Game, adb: &mut Adb) -> R<String> {
    if g.saves.is_empty() || !installed(&g.id, adb)? {
        return Err("Primero inicia el juego y comprueba que hay partidas.".into());
    }
    if !adb(&["shell", "ps", "-A", "-o", "NAME"])?
        .lines()
        .all(|s| s.trim() != g.id && !s.trim().starts_with(&format!("{}:", g.id)))
    {
        return Err("Cierra el juego antes de restaurar.".into());
    }
    let mut n = 0;
    for (src, dest) in &g.saves {
        verify_dir(src, 0)?;
        let (parent, _) = dest.rsplit_once('/').ok_or("Destino inválido")?;
        adb(&["shell", "mkdir", "-p", parent])?;
        let stage = format!("{dest}.androidlink-partial");
        let check =
            format!("if [ -e {dest} ] || [ -e {stage} ]; then echo occupied; else echo free; fi");
        if adb(&["shell", &check])?.trim() != "free" {
            continue;
        }
        adb(&["push", src.to_str().ok_or("Ruta inválida")?, &stage])?;
        adb(&["shell", "mv", "-nT", &stage, dest])?;
        adb(&["shell", "test", "!", "-e", &stage])?;
        n += 1;
    }
    Ok(format!(
        "Carpetas restauradas: {n} de {}. Se omiten destinos existentes.",
        g.saves.len()
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolation() {
        for serial in [
            "USB1",
            "192.168.1.1:5555",
            "emulator-5555",
            "emulator-5554;",
        ] {
            assert!(ready(serial, "Test", &mut |_| panic!()).is_err())
        }
        assert!(ready("emulator-5554", "Test", &mut |_| Ok("Other".into())).is_err());
        assert!(game(Path::new("."), "../bad-1").is_err());
    }
    #[test]
    fn split() {
        let g = Game {
            id: "pe.demo".into(),
            apks: vec!["base.apk".into(), "split-1.apk".into()],
            saves: vec![],
        };
        let mut installed = false;
        let mut calls = 0;
        let mut adb = |a: &[&str]| -> R<String> {
            match a[0] {
                "install-multiple" => {
                    assert_eq!(a.len(), 3);
                    installed = true;
                    calls += 1;
                    Ok("Success".into())
                }
                "shell" if a[1] == "pm" => Ok(if installed {
                    "package:pe.demo".into()
                } else {
                    String::new()
                }),
                "shell" if a[1] == "cmd" => Ok("pe.demo/.Main".into()),
                "shell" if a[1] == "am" => {
                    assert_eq!(a.last(), Some(&"pe.demo/.Main"));
                    Ok("Status: ok".into())
                },
                _ => panic!(),
            }
        };
        play(&g, &mut adb).unwrap();
        play(&g, &mut adb).unwrap();
        assert_eq!(calls, 1);
    }
}
))
        })
    }).ok_or_else(|| format!("No se encontró una actividad de inicio para {}. {}", g.id, resolved))?;
    let escaped = component.replace('
        "shell",
        "am",
        "start",
        "-W",
        "-a",
        "android.intent.action.MAIN",
        "-c",
        "android.intent.category.LAUNCHER",
        "-p",
        &g.id,
    ])?;
    if !res.lines().any(|l| l.trim() == "Status: ok") {
        return Err("Android no pudo abrir la actividad principal.".into());
    }
    Ok(format!(
        "Android inició {}. Comprueba la ventana del emulador.",
        g.id
    ))
}
pub fn restore(g: &Game, adb: &mut Adb) -> R<String> {
    if g.saves.is_empty() || !installed(&g.id, adb)? {
        return Err("Primero inicia el juego y comprueba que hay partidas.".into());
    }
    if !adb(&["shell", "ps", "-A", "-o", "NAME"])?
        .lines()
        .all(|s| s.trim() != g.id && !s.trim().starts_with(&format!("{}:", g.id)))
    {
        return Err("Cierra el juego antes de restaurar.".into());
    }
    let mut n = 0;
    for (src, dest) in &g.saves {
        verify_dir(src, 0)?;
        let (parent, _) = dest.rsplit_once('/').ok_or("Destino inválido")?;
        adb(&["shell", "mkdir", "-p", parent])?;
        let stage = format!("{dest}.androidlink-partial");
        let check =
            format!("if [ -e {dest} ] || [ -e {stage} ]; then echo occupied; else echo free; fi");
        if adb(&["shell", &check])?.trim() != "free" {
            continue;
        }
        adb(&["push", src.to_str().ok_or("Ruta inválida")?, &stage])?;
        adb(&["shell", "mv", "-nT", &stage, dest])?;
        adb(&["shell", "test", "!", "-e", &stage])?;
        n += 1;
    }
    Ok(format!(
        "Carpetas restauradas: {n} de {}. Se omiten destinos existentes.",
        g.saves.len()
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolation() {
        for serial in [
            "USB1",
            "192.168.1.1:5555",
            "emulator-5555",
            "emulator-5554;",
        ] {
            assert!(ready(serial, "Test", &mut |_| panic!()).is_err())
        }
        assert!(ready("emulator-5554", "Test", &mut |_| Ok("Other".into())).is_err());
        assert!(game(Path::new("."), "../bad-1").is_err());
    }
    #[test]
    fn split() {
        let g = Game {
            id: "pe.demo".into(),
            apks: vec!["base.apk".into(), "split-1.apk".into()],
            saves: vec![],
        };
        let mut installed = false;
        let mut calls = 0;
        let mut adb = |a: &[&str]| -> R<String> {
            match a[0] {
                "install-multiple" => {
                    assert_eq!(a.len(), 3);
                    installed = true;
                    calls += 1;
                    Ok("Success".into())
                }
                "shell" if a[1] == "pm" => Ok(if installed {
                    "package:pe.demo".into()
                } else {
                    String::new()
                }),
                "shell" if a[1] == "am" => Ok("Status: ok".into()),
                _ => panic!(),
            }
        };
        play(&g, &mut adb).unwrap();
        play(&g, &mut adb).unwrap();
        assert_eq!(calls, 1);
    }
}
, "\\$");
    let res = adb(&[
        "shell",
        "am",
        "start",
        "-W",
        "-a",
        "android.intent.action.MAIN",
        "-c",
        "android.intent.category.LAUNCHER",
        "-p",
        &g.id,
    ])?;
    if !res.lines().any(|l| l.trim() == "Status: ok") {
        return Err("Android no pudo abrir la actividad principal.".into());
    }
    Ok(format!(
        "Android inició {}. Comprueba la ventana del emulador.",
        g.id
    ))
}
pub fn restore(g: &Game, adb: &mut Adb) -> R<String> {
    if g.saves.is_empty() || !installed(&g.id, adb)? {
        return Err("Primero inicia el juego y comprueba que hay partidas.".into());
    }
    if !adb(&["shell", "ps", "-A", "-o", "NAME"])?
        .lines()
        .all(|s| s.trim() != g.id && !s.trim().starts_with(&format!("{}:", g.id)))
    {
        return Err("Cierra el juego antes de restaurar.".into());
    }
    let mut n = 0;
    for (src, dest) in &g.saves {
        verify_dir(src, 0)?;
        let (parent, _) = dest.rsplit_once('/').ok_or("Destino inválido")?;
        adb(&["shell", "mkdir", "-p", parent])?;
        let stage = format!("{dest}.androidlink-partial");
        let check =
            format!("if [ -e {dest} ] || [ -e {stage} ]; then echo occupied; else echo free; fi");
        if adb(&["shell", &check])?.trim() != "free" {
            continue;
        }
        adb(&["push", src.to_str().ok_or("Ruta inválida")?, &stage])?;
        adb(&["shell", "mv", "-nT", &stage, dest])?;
        adb(&["shell", "test", "!", "-e", &stage])?;
        n += 1;
    }
    Ok(format!(
        "Carpetas restauradas: {n} de {}. Se omiten destinos existentes.",
        g.saves.len()
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolation() {
        for serial in [
            "USB1",
            "192.168.1.1:5555",
            "emulator-5555",
            "emulator-5554;",
        ] {
            assert!(ready(serial, "Test", &mut |_| panic!()).is_err())
        }
        assert!(ready("emulator-5554", "Test", &mut |_| Ok("Other".into())).is_err());
        assert!(game(Path::new("."), "../bad-1").is_err());
    }
    #[test]
    fn split() {
        let g = Game {
            id: "pe.demo".into(),
            apks: vec!["base.apk".into(), "split-1.apk".into()],
            saves: vec![],
        };
        let mut installed = false;
        let mut calls = 0;
        let mut adb = |a: &[&str]| -> R<String> {
            match a[0] {
                "install-multiple" => {
                    assert_eq!(a.len(), 3);
                    installed = true;
                    calls += 1;
                    Ok("Success".into())
                }
                "shell" if a[1] == "pm" => Ok(if installed {
                    "package:pe.demo".into()
                } else {
                    String::new()
                }),
                "shell" if a[1] == "am" => Ok("Status: ok".into()),
                _ => panic!(),
            }
        };
        play(&g, &mut adb).unwrap();
        play(&g, &mut adb).unwrap();
        assert_eq!(calls, 1);
    }
}
