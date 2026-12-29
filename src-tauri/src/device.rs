use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Device {
    pub serial: String,
    pub state: String,
    pub model: String,
    pub transport: String,
}

pub fn valid_serial(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
}

pub fn parse_devices(output: &str) -> Vec<Device> {
    output
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with("List of devices") || line.starts_with('*') {
                return None;
            }
            let mut fields = line.split_whitespace();
            let serial = fields.next()?;
            if !valid_serial(serial) {
                return None;
            }
            let raw_state = fields.next()?;
            let state = match raw_state {
                "device" | "unauthorized" | "offline" | "recovery" | "bootloader" | "sideload" => {
                    raw_state
                }
                "no" => "no-permissions",
                _ => return None,
            };
            let transport = if serial.starts_with("emulator-") {
                "Emulador"
            } else if serial.contains(':') {
                "Red local"
            } else {
                "USB"
            };
            let mut model = String::from("Android");
            for item in fields {
                if let Some(name) = item.strip_prefix("model:") {
                    if !name.is_empty() {
                        model = name.replace('_', " ");
                    }
                }
            }
            Some(Device {
                serial: serial.into(),
                state: state.into(),
                model,
                transport: transport.into(),
            })
        })
        .collect()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Key {
    pub code: u8,
    pub x: u32,
    pub y: u32,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MirrorOptions {
    pub serial: String,
    pub max_size: u32,
    pub fps: u32,
    pub audio: bool,
    pub control: bool,
    pub view: String,
    pub mode: String,
    pub keys: Vec<Key>,
    pub width: u32,
    pub height: u32,
}
pub fn mirror_args(opts: &MirrorOptions) -> Result<Vec<String>, String> {
    if !valid_serial(&opts.serial)
        || ![720, 1080, 1440, 0].contains(&opts.max_size)
        || ![30, 60].contains(&opts.fps)
    {
        return Err("Identificador o configuración no permitida.".into());
    }
    let mut args = vec![
        "--serial".into(),
        opts.serial.clone(),
        "--max-size".into(),
        opts.max_size.to_string(),
        "--max-fps".into(),
        opts.fps.to_string(),
        "--window-title".into(),
        "AndroidLink | Pantalla".into(),
    ];
    match opts.view.as_str() {
        "auto" => {}
        "full" => args.push("--fullscreen".into()),
        "720" | "900" | "1080" => args.push(format!("--window-height={}", opts.view)),
        _ => return Err("Vista inválida".into()),
    }
    match opts.mode.as_str() {
        "normal" => {}
        "pad" if opts.control => args.push("--gamepad=uhid".into()),
        "keyboard" if opts.control => args.push("--keyboard=uhid".into()),
        "tap"
            if opts.control
                && (1..=24).contains(&opts.keys.len())
                && opts.width <= 16384
                && opts.height <= 16384 =>
        {
            for (i, k) in opts.keys.iter().enumerate() {
                if !(k.code == 32 || k.code.is_ascii_uppercase() || k.code.is_ascii_digit())
                    || k.x >= opts.width
                    || k.y >= opts.height
                    || opts.keys[..i].iter().any(|b| b.code == k.code)
                {
                    return Err("Mapa de teclas inválido".into());
                }
            }
            args.push("--keyboard=disabled".into());
        }
        _ => return Err("Activa el control y configura el perfil de juego.".into()),
    }
    if !opts.audio {
        args.push("--no-audio".into());
    }
    if !opts.control {
        args.push("--no-control".into());
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn states_and_models() {
        let d = parse_devices(
            "List of devices attached\nabc device usb:1-2 model:Pixel_8 transport_id:1\r\ndef unauthorized\n192.168.1.2:5555 offline\n* daemon started successfully\n",
        );
        assert_eq!(d.len(), 3);
        assert_eq!(d[0].model, "Pixel 8");
        assert_eq!(d[1].state, "unauthorized");
        assert_eq!(d[2].transport, "Red local");
    }
    #[test]
    fn empty_and_invalid() {
        assert!(parse_devices("List of devices attached\n").is_empty());
        assert!(parse_devices("bad;serial device\n--help device\nunknown malformed").is_empty());
    }
    #[test]
    fn rejects_invalid_options() {
        let mut o = MirrorOptions {
            serial: "abc".into(),
            max_size: 1080,
            fps: 30,
            audio: false,
            control: false,
            view: "auto".into(),
            mode: "normal".into(),
            keys: vec![],
            width: 0,
            height: 0,
        };
        let args = mirror_args(&o).unwrap();
        assert!(args.contains(&"--no-audio".into()));
        assert!(args.contains(&"--no-control".into()));
        o.serial = "--help".into();
        assert!(mirror_args(&o).is_err());
        o.serial = "abc".into();
        o.fps = 999;
        assert!(mirror_args(&o).is_err());
    }
}

#[test]
fn gaming() {
    let mut o = MirrorOptions {
        serial: "USB1".into(),
        max_size: 0,
        fps: 60,
        audio: true,
        control: true,
        view: "full".into(),
        mode: "tap".into(),
        keys: vec![Key {
            code: 65,
            x: 55,
            y: 12,
        }],
        width: 100,
        height: 60,
    };
    let a = mirror_args(&o).unwrap();
    assert!(a.contains(&"--fullscreen".into()) && a.contains(&"--keyboard=disabled".into()));
    o.keys[0].x = 100;
    assert!(mirror_args(&o).is_err());
    o.mode = "pad".into();
    assert!(mirror_args(&o).unwrap().contains(&"--gamepad=uhid".into()));
    o.control = false;
    assert!(mirror_args(&o).is_err());
}
