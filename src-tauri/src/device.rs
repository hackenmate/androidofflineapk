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
pub struct MirrorOptions {
    pub serial: String,
    pub max_size: u32,
    pub fps: u32,
    pub audio: bool,
    pub control: bool,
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
