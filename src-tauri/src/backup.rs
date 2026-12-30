use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
pub fn valid(id: &str) -> bool {
    id.len() <= 200
        && id.contains('.')
        && id.split('.').all(|p| {
            p.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}
pub fn packages(raw: &str) -> Vec<String> {
    let mut ids: Vec<_> = raw
        .lines()
        .filter_map(|l| l.trim().strip_prefix("package:"))
        .filter(|s| valid(s))
        .map(String::from)
        .collect();
    ids.sort();
    ids.dedup();
    ids
}
fn apks(raw: &str) -> Result<Vec<String>, String> {
    let mut paths = vec![];
    for l in raw.lines().filter(|l| !l.trim().is_empty()) {
        let s = l
            .trim()
            .strip_prefix("package:")
            .ok_or("Respuesta de paquetes inválida")?;
        if !s.starts_with("/data/app/")
            || !s.ends_with(".apk")
            || s.contains("..")
            || !s
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-~+=".contains(&b))
            || paths.len() >= 256
        {
            return Err("Ruta de APK no compatible".into());
        }
        paths.push(s.to_owned());
    }
    if !paths.iter().any(|s| s.ends_with("/base.apk")) {
        return Err("No se encontró el APK base accesible.".into());
    }
    Ok(paths)
}
fn size(p: &Path) -> Result<u64, String> {
    let m = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if m.is_symlink() {
        return Err("Enlace no admitido".into());
    }
    if m.is_file() {
        return Ok(m.len());
    }
    let mut n = 0;
    for e in fs::read_dir(p).map_err(|e| e.to_string())? {
        n += size(&e.map_err(|e| e.to_string())?.path())?;
    }
    Ok(n)
}
pub fn copy_game(
    root: &Path,
    id: &str,
    apk: bool,
    saves: bool,
    mut adb: impl FnMut(&[&str]) -> Result<String, String>,
) -> Result<String, String> {
    if !valid(id) || (!apk && !saves) {
        return Err("Selección incorrecta".into());
    }
    if !packages(&adb(&[
        "shell", "pm", "list", "packages", "-3", "--user", "0",
    ])?)
    .iter()
    .any(|s| s == id)
    {
        return Err("El paquete no está instalado en el perfil principal.".into());
    }
    let tag = format!(
        "{}-{}",
        id,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    );
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = root.join(format!(".partial-{tag}"));
    let dest = root.join(tag);
    fs::create_dir(&tmp).map_err(|e| e.to_string())?;
    let run = || -> Result<String, String> {
        let mut log = vec![id.to_owned()];
        let mut count = 0;
        if apk {
            let files = apks(&adb(&["shell", "pm", "path", "--user", "0", id])?)?;
            for (i, path) in files.iter().enumerate() {
                let name = if path.ends_with("/base.apk") {
                    "base.apk".to_string()
                } else {
                    format!("split-{i}.apk")
                };
                let local = tmp.join(&name);
                adb(&["pull", path, local.to_str().ok_or("Ruta inválida")?])?;
                if !local.is_file() || size(&local)? == 0 {
                    return Err("APK incompleto".into());
                }
                log.push(format!(
                    "{name} ← {}",
                    path.rsplit('/').next().unwrap_or_default()
                ));
                count += 1;
            }
        }
        let mut saved = 0;
        if saves {
            let base = format!("/sdcard/Android/data/{id}/files");
            let mut dirs = vec![
                format!("{base}/saves"),
                format!("{base}/Saves"),
                format!("{base}/Saved/SaveGames"),
            ];
            if id == "com.mojang.minecraftpe" {
                dirs = vec![
                    format!("{base}/games/com.mojang/minecraftWorlds"),
                    "/sdcard/games/com.mojang/minecraftWorlds".into(),
                ]
            }
            for (i, path) in dirs.iter().enumerate() {
                if adb(&["shell", "test", "-d", path]).is_err() {
                    continue;
                }
                let local = tmp.join(format!("partidas-{i}"));
                adb(&["pull", path, local.to_str().ok_or("Ruta inválida")?])?;
                if size(&local)? > 0 {
                    saved += 1;
                    log.push(format!("partidas-{i} ← {path}"));
                }
            }
            adb(&["get-state"])?;
            if saved == 0 {
                if count == 0 {
                    return Err("Sin partidas accesibles en las carpetas compatibles. Revisa el almacenamiento o usa la exportación del juego.".into());
                }
                log.push("Sin partidas accesibles en las carpetas compatibles.".into());
            }
        }
        let n = size(&tmp)?;
        let summary = format!("{count} APK · {saved} carpetas de partidas · {n} bytes");
        log.push(summary.clone());
        fs::write(tmp.join("inventario.txt"), log.join("\n")).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
        Ok(format!(
            "{}{} · {}",
            summary,
            if saves && saved == 0 {
                " · Solo se copió la aplicación. No se encontraron partidas accesibles."
            } else {
                ""
            },
            dest.display()
        ))
    };
    let mut run = run;
    let result = run();
    if result.is_err() {
        let _ = fs::remove_dir_all(tmp);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths() {
        assert!(!valid("a.b;rm"));
        assert!(!valid("../abc"));
        assert!(apks("package:/data/app/../base.apk").is_err());
        assert!(apks("package:/data/app/foo/split.apk").is_err());
        assert_eq!(
            packages("package:x.y\r\npackage:x.y\npackage:bad;cmd"),
            vec!["x.y"]
        );
    }
    #[test]
    fn usb_simulado() {
        let root = std::env::temp_dir().join(format!("al-test-{}", std::process::id()));
        let id = "com.mojang.minecraftpe";
        let fake = |args: &[&str]| -> Result<String, String> {
            match args{
                ["shell","pm","list",..]=>Ok(format!("package:{id}")),
                ["shell","pm","path",..]=>Ok("package:/data/app/~~xx==/game/base.apk\npackage:/data/app/~~xx==/game/split_config.arm64.apk".into()),
                ["shell","test","-d",p] if p.starts_with("/sdcard/Android/")=>Ok(String::new()),
                ["pull",p,d]=>{if p.ends_with(".apk"){fs::write(d,b"apk").unwrap()}else{fs::create_dir(d).unwrap();fs::write(Path::new(d).join("level.dat"),b"test").unwrap()} Ok(String::new())},
                ["get-state"]=>Ok("device".into()),
                _=>Err("sin acceso".into())
            }
        };
        let r = copy_game(&root, id, true, true, fake).unwrap();
        assert!(r.contains("2 APK · 1 carpetas"));
        let dir = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
        assert_eq!(fs::read(dir.join("partidas-0/level.dat")).unwrap(), b"test");
        assert!(dir.join("split-1.apk").is_file());
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(
            copy_game(&root, id, true, true, |a| {
                if a[0] == "pull" && a[1].contains("split") {
                    Err("USB desconectado".into())
                } else {
                    fake(a)
                }
            })
            .is_err()
        );
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        assert!(
            copy_game(&root, id, false, true, |a| if a.contains(&"test") {
                Err("privado".into())
            } else {
                fake(a)
            })
            .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
}
