//! Which full-screen sizes this computer's screen accepts. The game asks the system for
//! the exact size chosen in its menu; a size the screen doesn't list fails
//! (DISP_CHANGE_BADMODE, "returned -2" in Wine's log) and the game closes. The tool uses
//! this list to leave those sizes unticked and mark them.

use crate::patcher::{self, Res};
use std::path::Path;

/// The sizes the screen accepts, sorted, or None if they can't be read here. The game
/// folder (when known) tells which Wine prefix runs it, and so which Wine driver.
pub fn supported_modes(game_dir: Option<&Path>) -> Option<Vec<Res>> {
    let mut modes = read_modes();
    #[cfg(not(windows))]
    if wine_uses_wayland(game_dir) {
        modes = wine_virtual_modes(modes.iter().copied().max_by_key(|m| m.w as u64 * m.h as u64));
    }
    #[cfg(windows)]
    let _ = game_dir;
    modes.retain(|m| m.w > 0 && m.h > 0);
    modes.sort();
    modes.dedup();
    if modes.is_empty() {
        None
    } else {
        Some(modes)
    }
}

/// Whether the screen accepts this size (true when the list is unknown: nothing to say).
pub fn accepts(modes: &Option<Vec<Res>>, v: Res) -> bool {
    match modes {
        Some(list) => list.contains(&v),
        None => true,
    }
}

/// Room a framed window needs around its client area: borders, title bar, and a
/// desktop panel (estimated). A window bigger than the screen makes the game hang on
/// the loading screen (tested with Wine on niri: the compositor shrinks it).
pub const WINDOW_MARGIN: (u32, u32) = (16, 64);

/// The screen's size: its largest mode.
pub fn screen_size(modes: &Option<Vec<Res>>) -> Option<Res> {
    modes.as_ref()?.iter().copied().max_by_key(|m| m.w as u64 * m.h as u64)
}

/// Whether a window of this client size fits the screen (true when the screen is
/// unknown). A framed window needs room for its title and border; a borderless one
/// can be as big as the screen.
pub fn fits_window(modes: &Option<Vec<Res>>, v: Res, borderless: bool) -> bool {
    let Some(screen) = screen_size(modes) else { return true };
    let (mw, mh) = if borderless { (0, 0) } else { WINDOW_MARGIN };
    v == patcher::r(800, 600) || (v.w + mw <= screen.w && v.h + mh <= screen.h)
}

/// Whether the game can use this size: the screen accepts it or, in window mode, it fits.
pub fn usable(modes: &Option<Vec<Res>>, v: Res, windowed: bool, borderless: bool) -> bool {
    if windowed {
        fits_window(modes, v, borderless)
    } else {
        accepts(modes, v)
    }
}

/// Chosen sizes that don't fit the screen as a window, as "W x H".
pub fn too_big_for_window(modes: &Option<Vec<Res>>, entries: &[Res], borderless: bool) -> Vec<String> {
    entries.iter().filter(|&&v| !fits_window(modes, v, borderless)).map(|v| format!("{} x {}", v.w, v.h)).collect()
}

/// Chosen sizes (besides 800 x 600) the screen doesn't accept, as "W x H".
pub fn refused(modes: &Option<Vec<Res>>, entries: &[Res]) -> Vec<String> {
    entries
        .iter()
        .filter(|&&v| v != patcher::r(800, 600) && !accepts(modes, v))
        .map(|v| format!("{} x {}", v.w, v.h))
        .collect()
}

/// The default list without the sizes the screen doesn't accept.
pub fn default_entries(modes: &Option<Vec<Res>>) -> Vec<Res> {
    let kept: Vec<Res> =
        patcher::DEFAULT_ENTRIES.iter().copied().filter(|&v| v == patcher::r(800, 600) || accepts(modes, v)).collect();
    patcher::normalize(&kept)
}

#[cfg(windows)]
fn read_modes() -> Vec<Res> {
    use windows_sys::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW};
    let mut out = Vec::new();
    let mut i = 0u32;
    loop {
        // SAFETY: DEVMODEW is plain data; dmSize tells the system how much it may fill.
        let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        // primary display (null name); mode numbers from 0 until it says no more
        let ok = unsafe { EnumDisplaySettingsW(std::ptr::null(), i, &mut dm) };
        if ok == 0 || i > 10_000 {
            break;
        }
        out.push(patcher::r(dm.dmPelsWidth, dm.dmPelsHeight));
        i += 1;
    }
    out
}

#[cfg(not(windows))]
fn read_modes() -> Vec<Res> {
    // Wine takes its full-screen sizes from the X server (XWayland too), as xrandr lists
    // them; without xrandr, the monitor's own list from the kernel.
    let from_xrandr = std::process::Command::new("xrandr")
        .arg("--query")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_xrandr(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();
    if !from_xrandr.is_empty() {
        return from_xrandr;
    }
    read_drm()
}

/// Sizes Wine's win32u makes up when the driver reports a single mode, which is what
/// winewayland.drv gets from nearly every compositor (wl_output sends the current mode
/// only): `default_sizes` in dlls/win32u/sysparams.c.
const WINE_VIRTUAL_SIZES: [(u32, u32); 24] = [
    (640, 480), (800, 600), (1024, 768), (1152, 864), (1280, 960), (1600, 1200),
    (960, 540), (1280, 720), (1600, 900), (1920, 1080), (2560, 1440), (2880, 1620), (3200, 1800),
    (1440, 900), (1680, 1050), (1920, 1200), (2560, 1600),
    (1440, 960), (1920, 1280),
    (2560, 1080),
    (1920, 800), (3840, 1600),
    (1280, 1024),
    (1280, 768),
];

/// What Wine lists with winewayland.drv: its virtual sizes that fit the screen (long
/// side against long side, turned for a portrait screen), plus the screen's own size.
#[cfg_attr(windows, allow(dead_code))]
pub fn wine_virtual_modes(native: Option<Res>) -> Vec<Res> {
    let Some(n) = native else { return vec![] };
    let (long, short) = (n.w.max(n.h), n.w.min(n.h));
    let mut out: Vec<Res> = WINE_VIRTUAL_SIZES
        .iter()
        .filter(|&&(w, h)| w <= long && h <= short)
        .map(|&(w, h)| if n.h > n.w { patcher::r(h, w) } else { patcher::r(w, h) })
        .collect();
    out.push(n);
    out
}

/// Whether Wine will draw with its Wayland driver: the first driver of the prefix's
/// list (HKCU\Software\Wine\Drivers, "Graphics"; Wine's default is "mac,x11,wayland")
/// that can start here.
#[cfg(not(windows))]
fn wine_uses_wayland(game_dir: Option<&Path>) -> bool {
    // the prefix is the folder holding drive_c
    let user_reg = game_dir
        .and_then(|d| d.ancestors().find(|a| a.file_name().is_some_and(|n| n == "drive_c")))
        .and_then(Path::parent)
        .map(|p| String::from_utf8_lossy(&patcher::read(&p.join("user.reg"))).into_owned())
        .unwrap_or_default();
    let set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    wine_driver(&user_reg, set("DISPLAY"), set("WAYLAND_DISPLAY")) == Some("wayland")
}

/// The Wine graphics driver that will start: the first of the list that has its display.
#[cfg_attr(windows, allow(dead_code))]
pub fn wine_driver(user_reg: &str, x11: bool, wayland: bool) -> Option<&'static str> {
    let list = registry_value(user_reg, "Software\\\\Wine\\\\Drivers", "Graphics").unwrap_or_else(|| "mac,x11,wayland".into());
    list.split(',').map(|d| d.trim().to_ascii_lowercase()).find_map(|d| match d.as_str() {
        "x11" if x11 => Some("x11"),
        "wayland" if wayland => Some("wayland"),
        _ => None,
    })
}

/// A string value in a Wine .reg file: `[key]` (backslashes doubled, as written there),
/// then `"name"="value"`.
#[cfg_attr(windows, allow(dead_code))]
fn registry_value(reg: &str, key: &str, name: &str) -> Option<String> {
    let header = format!("[{}]", key).to_ascii_lowercase();
    let wanted = format!("\"{}\"=", name).to_ascii_lowercase();
    let mut inside = false;
    for line in reg.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line.to_ascii_lowercase().starts_with(&header);
        } else if inside && line.to_ascii_lowercase().starts_with(&wanted) {
            return Some(line[wanted.len()..].trim_matches('"').to_string());
        }
    }
    None
}

/// Modes of the primary output in `xrandr --query`, or of every connected output if
/// none is marked primary. Interlaced modes ("1920x1080i") are left out.
#[cfg_attr(windows, allow(dead_code))]
pub fn parse_xrandr(text: &str) -> Vec<Res> {
    let mut primary = Vec::new();
    let mut all = Vec::new();
    let mut current: Option<bool> = None; // Some(is_primary) inside a connected output
    for line in text.lines() {
        if !line.starts_with(char::is_whitespace) {
            let mut words = line.split_whitespace();
            let _name = words.next();
            current = match words.next() {
                Some("connected") => Some(line.split_whitespace().nth(2) == Some("primary")),
                _ => None,
            };
            continue;
        }
        let Some(is_primary) = current else { continue };
        let Some(v) = line.split_whitespace().next().and_then(parse_size) else { continue };
        all.push(v);
        if is_primary {
            primary.push(v);
        }
    }
    if primary.is_empty() {
        all
    } else {
        primary
    }
}

/// "1920x1080" -> 1920 x 1080 (digits only on both sides).
fn parse_size(s: &str) -> Option<Res> {
    let (w, h) = s.split_once('x')?;
    if w.is_empty() || h.is_empty() || !w.bytes().chain(h.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(patcher::r(w.parse().ok()?, h.parse().ok()?))
}

#[cfg(not(windows))]
fn read_drm() -> Vec<Res> {
    let mut out = Vec::new();
    let Ok(dir) = std::fs::read_dir("/sys/class/drm") else { return out };
    for entry in dir.flatten() {
        let p = entry.path();
        let connected = std::fs::read_to_string(p.join("status")).map(|s| s.trim() == "connected").unwrap_or(false);
        if !connected {
            continue;
        }
        if let Ok(modes) = std::fs::read_to_string(p.join("modes")) {
            out.extend(modes.lines().filter_map(|l| parse_size(l.trim())));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xrandr_primary_output() {
        let text = "Screen 0: minimum 16 x 16, current 1920 x 1080, maximum 32767 x 32767
HDMI-1 connected 2560x1440+1920+0 (normal) 600mm x 340mm
   2560x1440     59.95*+
eDP-1 connected primary 1920x1080+0+0 (normal left inverted right x axis y axis) 290mm x 170mm
   1920x1080     59.96*+
   1920x1080i    60.00
   1368x768      59.88
DP-1 disconnected (normal left inverted right x axis y axis)
";
        assert_eq!(parse_xrandr(text), vec![patcher::r(1920, 1080), patcher::r(1368, 768)]);
        let no_primary = text.replace(" primary", "");
        assert_eq!(parse_xrandr(&no_primary).len(), 3);
    }

    #[test]
    fn wine_wayland_list() {
        let m = wine_virtual_modes(Some(patcher::r(1920, 1080)));
        assert!(m.contains(&patcher::r(1280, 720)) && m.contains(&patcher::r(1920, 800)) && m.contains(&patcher::r(1280, 1024)));
        assert!(!m.contains(&patcher::r(1920, 1200)) && !m.contains(&patcher::r(1366, 768)) && !m.contains(&patcher::r(2560, 1080)));
        let portrait = wine_virtual_modes(Some(patcher::r(1080, 1920)));
        assert!(portrait.contains(&patcher::r(720, 1280)) && portrait.contains(&patcher::r(1080, 1920)));
        assert!(wine_virtual_modes(None).is_empty());
    }

    #[test]
    fn wine_driver_choice() {
        let reg = "WINE REGISTRY Version 2\n\n[Software\\\\Wine\\\\Drivers] 1734000000\n#time=1\n\"Graphics\"=\"wayland,x11\"\n\n[Software\\\\Wine\\\\X11 Driver]\n";
        assert_eq!(wine_driver("", true, true), Some("x11"));
        assert_eq!(wine_driver("", false, true), Some("wayland"));
        assert_eq!(wine_driver(reg, true, true), Some("wayland"));
        assert_eq!(wine_driver(reg, true, false), Some("x11"));
        assert_eq!(wine_driver("", false, false), None);
    }

    #[test]
    fn window_must_fit_the_screen() {
        let modes = Some(vec![patcher::r(800, 600), patcher::r(1600, 900), patcher::r(1920, 1080)]);
        assert!(fits_window(&modes, patcher::r(1600, 900), false));
        assert!(!fits_window(&modes, patcher::r(1920, 1080), false)); // what hung on the loading screen
        assert!(!fits_window(&modes, patcher::r(1680, 1050), false));
        assert!(fits_window(&modes, patcher::r(800, 600), false));
        assert!(fits_window(&None, patcher::r(3840, 2160), false));
        let both = [patcher::r(1600, 900), patcher::r(1920, 1080)];
        assert_eq!(too_big_for_window(&modes, &both, false), vec!["1920 x 1080"]);
        // without a frame the screen's own size fits, but nothing bigger
        assert!(fits_window(&modes, patcher::r(1920, 1080), true));
        assert!(!fits_window(&modes, patcher::r(1920, 1200), true));
        assert!(too_big_for_window(&modes, &both, true).is_empty());
        // in a window the screen needn't list the size, only fit it
        assert!(usable(&modes, patcher::r(1366, 768), true, false));
        assert!(!usable(&modes, patcher::r(1366, 768), false, false));
    }

    #[test]
    fn default_list_without_unsupported() {
        let modes = Some(vec![patcher::r(800, 600), patcher::r(1280, 720), patcher::r(1920, 1080)]);
        let d = default_entries(&modes);
        assert_eq!(d, vec![patcher::r(800, 600), patcher::r(1280, 720), patcher::r(1920, 1080)]);
        assert_eq!(default_entries(&None), patcher::normalize(&patcher::DEFAULT_ENTRIES));
    }
}
