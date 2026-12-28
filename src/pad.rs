// Linux joydev, Xbox-style layout. Steam Input can alternatively emit keyboard events.
use crate::ui::App;
use slint::Weak;
use std::{
    fs::File,
    io::Read,
    time::{Duration, Instant},
};
fn key(kind: u8, id: u8, v: i16) -> Option<i32> {
    match (kind, id, v) {
        (1, 0, 1) => Some(5),
        (1, 1, 1) => Some(6),
        (1, 4, 1) => Some(3),
        (1, 5, 1) => Some(4),
        (1, 3, 1) => Some(7),
        (2, 1 | 7, ..) if v.unsigned_abs() > 16000 => Some(if v < 0 { 1 } else { 2 }),
        (2, 0 | 6, ..) if v.unsigned_abs() > 16000 => Some(if v < 0 { 3 } else { 4 }),
        _ => None,
    }
}
pub fn listen(app: Weak<App>) {
    if std::env::var_os("CYBERMOD_KEYBOARD_ONLY").is_some() {
        return;
    }
    std::thread::spawn(move || {
        use std::os::unix::fs::OpenOptionsExt;
        loop {
            if let Ok(mut f) = File::options()
                .read(true)
                .custom_flags(0o4000)
                .open("/dev/input/js0")
            {
                let mut held = None;
                loop {
                    let mut b = [0; 8];
                    match f.read_exact(&mut b) {
                        Ok(()) => {
                            let (kind, id) = (b[6], b[7]);
                            let k = key(kind, id, i16::from_le_bytes([b[4], b[5]]));
                            if kind == 2 {
                                if held.is_some_and(|(axis, last, _)| axis == id && Some(last) == k)
                                {
                                    continue;
                                }
                                if k.is_some() || held.is_some_and(|(axis, _, _)| axis == id) {
                                    held = k.map(|x| {
                                        (id, x, Instant::now() + Duration::from_millis(380))
                                    });
                                }
                            }
                            if let Some(k) = k {
                                let _ = app.upgrade_in_event_loop(move |a| {
                                    if a.get_focused() {
                                        a.invoke_input(k)
                                    }
                                });
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            if let Some((_, k, next)) = &mut held {
                                if *next <= Instant::now() {
                                    let k = *k;
                                    let _ = app.upgrade_in_event_loop(move |a| {
                                        if a.get_focused() {
                                            a.invoke_input(k)
                                        }
                                    });
                                    *next = Instant::now() + Duration::from_millis(140);
                                }
                            }
                            std::thread::sleep(Duration::from_millis(24));
                        }
                        Err(_) => break,
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(3));
        }
    });
}
#[test]
fn mappings() {
    assert_eq!(key(2, 7, -32767), Some(1));
    assert_eq!(key(1, 0, 1), Some(5));
    assert_eq!(key(2, 0, 100), None);
    assert_eq!(key(129, 0, 1), None);
}
