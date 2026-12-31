#[path = "../../src-tauri/src/backup.rs"]
mod backup;
#[path = "../../src-tauri/src/virtual_core.rs"]
mod virtual_core;
use std::{fs, path::Path, process::Command};
fn adb(args: &[&str]) -> Result<String, String> {
    let o = Command::new("adb")
        .args(["-s", "emulator-5554"])
        .args(args)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if o.status.success() {
        Ok(out)
    } else {
        Err(format!(
            "{args:?}: {out} {}",
            String::from_utf8_lossy(&o.stderr)
        ))
    }
}
fn main() {
    let name = adb(&["emu", "avd", "name"]).unwrap();
    virtual_core::ready("emulator-5554", name.lines().next().unwrap(), &mut adb).unwrap();
    let pkg = "pe.androidlink.taptest";
    let root = Path::new("library");
    adb(&["install", "tap.apk"]).unwrap();
    adb(&[
        "shell",
        "mkdir",
        "-p",
        "/sdcard/Android/data/pe.androidlink.taptest/files/saves",
    ])
    .unwrap();
    fs::write("score.txt", "47").unwrap();
    adb(&[
        "push",
        "score.txt",
        "/sdcard/Android/data/pe.androidlink.taptest/files/saves/score.txt",
    ])
    .unwrap();
    backup::copy_game(root, pkg, true, true, adb).unwrap();
    let tag = fs::read_dir(root)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name();
    let game = virtual_core::game(root, tag.to_str().unwrap()).unwrap();
    assert!(!game.saves.is_empty());
    adb(&["uninstall", pkg]).unwrap();
    println!("{}", virtual_core::play(&game, &mut adb).unwrap());
    let mut screen = String::new();
    let mut visible = false;
    for _ in 0..6 {
        std::thread::sleep(std::time::Duration::from_secs(2));
        adb(&["shell", "rm", "-f", "/sdcard/window.xml"]).unwrap();
        if adb(&["shell", "uiautomator", "dump", "/sdcard/window.xml"]).is_err() {
            continue;
        }
        screen = adb(&["shell", "cat", "/sdcard/window.xml"]).unwrap_or_default();
        visible = screen.split("<node ").any(|node| {
            let attrs = node.split('>').next().unwrap_or_default();
            attrs.contains("package=\"pe.androidlink.taptest\"")
                && attrs.to_ascii_lowercase().contains("text=\"pulso 0\"")
        });
        if visible { break; }
    }
    assert!(visible, "Pulso no apareció: {screen}");
    adb(&["shell", "pidof", pkg]).unwrap();
    adb(&["shell", "am", "force-stop", pkg]).unwrap();
    println!("{}", virtual_core::restore(&game, &mut adb).unwrap());
    assert_eq!(
        adb(&[
            "shell",
            "cat",
            "/sdcard/Android/data/pe.androidlink.taptest/files/saves/score.txt"
        ])
        .unwrap(),
        "47"
    );
    assert!(
        virtual_core::restore(&game, &mut adb)
            .unwrap()
            .contains("0 de")
    );
    println!("PASS import, install, UI, restore, no overwrite");
}
