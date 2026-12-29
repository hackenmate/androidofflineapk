use super::*;
#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> *mut std::ffi::c_void;
    fn GetWindowThreadProcessId(hwnd: *mut std::ffi::c_void, pid: *mut u32) -> u32;
    fn GetAsyncKeyState(key: i32) -> i16;
}
#[cfg(windows)]
fn focused(pid: u32) -> bool {
    let mut owner = 0;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut owner);
    }
    owner == pid
}
#[cfg(windows)]
pub fn listen(app: AppHandle, pid: u32, path: PathBuf, opts: MirrorOptions) {
    thread::spawn(move || {
        let mut prev = vec![true; opts.keys.len()];
        let mut pending: Vec<(Child, Instant)> = vec![];
        loop {
            thread::sleep(Duration::from_millis(12));
            pending.retain_mut(|(c, t)| {
                if t.elapsed() > Duration::from_secs(3) {
                    let _ = c.kill();
                    let _ = c.wait();
                    return false;
                }
                matches!(c.try_wait(), Ok(None))
            });
            let state = app.state::<Session>();
            if !state
                .0
                .lock()
                .is_ok_and(|s| s.child.as_ref().is_some_and(|c| c.id() == pid))
            {
                break;
            }
            if !focused(pid) {
                prev.fill(true);
                continue;
            }
            for (i, k) in opts.keys.iter().enumerate() {
                let pressed = unsafe { GetAsyncKeyState(k.code as i32) } < 0;
                if pressed && !prev[i] && pending.len() < 4 && focused(pid) {
                    if let Ok(mut cmd) = command(&path, "adb.exe") {
                        if let Ok(c) = cmd
                            .args([
                                "-s",
                                &opts.serial,
                                "shell",
                                "input",
                                "tap",
                                &k.x.to_string(),
                                &k.y.to_string(),
                            ])
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                        {
                            pending.push((c, Instant::now()));
                        }
                    }
                }
                prev[i] = pressed;
            }
        }
        for (mut c, _) in pending {
            let _ = c.kill();
            let _ = c.wait();
        }
    });
}
