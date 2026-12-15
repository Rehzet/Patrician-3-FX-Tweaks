//! The system's light/dark setting and accent colour, so the window looks like the rest of
//! the desktop. Windows: the registry keys Settings writes. Linux: the freedesktop portal
//! (GNOME, KDE Plasma 6 and most others), then gsettings, then KDE's kdeglobals. Anything
//! that can't be read falls back to dark with egui's own blue.

use eframe::egui::Color32;

pub struct SystemTheme {
    pub dark: bool,
    pub accent: Option<Color32>,
}

pub fn read() -> SystemTheme {
    // P3_TEMA=claro|oscuro forces one (to check both looks)
    let forced = std::env::var("P3_TEMA").ok();
    let (dark, accent) = read_system();
    let dark = match forced.as_deref() {
        Some("claro") => false,
        Some("oscuro") => true,
        _ => dark.unwrap_or(true),
    };
    SystemTheme { dark, accent }
}

#[cfg(windows)]
fn read_system() -> (Option<bool>, Option<Color32>) {
    let light = reg_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme");
    // 0xAABBGGRR
    let accent = reg_dword(r"Software\Microsoft\Windows\DWM", "AccentColor")
        .map(|v| Color32::from_rgb(v as u8, (v >> 8) as u8, (v >> 16) as u8));
    (light.map(|v| v == 0), accent)
}

#[cfg(windows)]
fn reg_dword(key: &str, value: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (key, value) = (wide(key), wide(value));
    let mut data: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut data as *mut u32 as *mut _,
            &mut size,
        )
    };
    (rc == 0).then_some(data)
}

#[cfg(not(windows))]
fn read_system() -> (Option<bool>, Option<Color32>) {
    let portal_scheme = portal("color-scheme").and_then(|s| parse_numbers(&s).last().copied());
    // 1 = prefers dark, 2 = prefers light, 0 = no preference
    let mut dark = match portal_scheme {
        Some(n) if n == 1.0 => Some(true),
        Some(n) if n == 2.0 => Some(false),
        _ => None,
    };
    let mut accent = portal("accent-color").and_then(|s| {
        let n = parse_numbers(&s);
        // out of range = "not set"
        (n.len() >= 3 && n[n.len() - 3..].iter().all(|c| (0.0..=1.0).contains(c))).then(|| {
            let c = &n[n.len() - 3..];
            Color32::from_rgb((c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8)
        })
    });
    if dark.is_none() {
        dark = gsettings("color-scheme").and_then(|s| match s.as_str() {
            "prefer-dark" => Some(true),
            "prefer-light" => Some(false),
            _ => None,
        });
    }
    if dark.is_none() {
        dark = gsettings("gtk-theme").map(|s| s.to_lowercase().contains("dark"));
    }
    if accent.is_none() {
        accent = gsettings("accent-color").and_then(|s| gnome_accent(&s));
    }
    if dark.is_none() || accent.is_none() {
        let (kde_dark, kde_accent) = kdeglobals();
        dark = dark.or(kde_dark);
        accent = accent.or(kde_accent);
    }
    (dark, accent)
}

/// One org.freedesktop.appearance value from the portal, as the tool printed it.
#[cfg(not(windows))]
fn portal(key: &str) -> Option<String> {
    let busctl = [
        "--user", "call", "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings", "ReadOne", "ss", "org.freedesktop.appearance", key,
    ];
    let gdbus = [
        "call", "--session", "--dest", "org.freedesktop.portal.Desktop", "--object-path",
        "/org/freedesktop/portal/desktop", "--method", "org.freedesktop.portal.Settings.ReadOne",
        "org.freedesktop.appearance", key,
    ];
    run("busctl", &busctl).or_else(|| run("gdbus", &gdbus))
}

#[cfg(not(windows))]
fn gsettings(key: &str) -> Option<String> {
    run("gsettings", &["get", "org.gnome.desktop.interface", key]).map(|s| s.trim_matches('\'').to_owned())
}

/// GNOME 47's named accents (libadwaita's values).
#[cfg(not(windows))]
fn gnome_accent(name: &str) -> Option<Color32> {
    let rgb = match name {
        "blue" => 0x3584e4,
        "teal" => 0x2190a4,
        "green" => 0x3a944a,
        "yellow" => 0xc88800,
        "orange" => 0xed5b00,
        "red" => 0xe62d42,
        "pink" => 0xd56199,
        "purple" => 0x9141ac,
        "slate" => 0x6f8396,
        _ => return None,
    };
    Some(Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8))
}

/// KDE: [General] AccentColor=r,g,b and the colour scheme's name.
#[cfg(not(windows))]
fn kdeglobals() -> (Option<bool>, Option<Color32>) {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")));
    let Some(text) = base.and_then(|b| std::fs::read_to_string(b.join("kdeglobals")).ok()) else {
        return (None, None);
    };
    let mut section = "";
    let (mut dark, mut accent) = (None, None);
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match (section, k.trim()) {
            ("[General]", "ColorScheme") => dark = Some(v.to_lowercase().contains("dark")),
            ("[General]", "AccentColor") => {
                let c: Vec<u8> = v.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                if c.len() >= 3 {
                    accent = Some(Color32::from_rgb(c[0], c[1], c[2]));
                }
            }
            _ => {}
        }
    }
    (dark, accent)
}

#[cfg(not(windows))]
fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(cmd).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned()).filter(|s| !s.is_empty())
}

/// Every number in a busctl/gdbus reply ("v (ddd) 0.2 0.5 0.9", "(<<(0.2, 0.5, 0.9)>>,)").
#[cfg(not(windows))]
fn parse_numbers(s: &str) -> Vec<f64> {
    s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
        .filter_map(|p| p.parse().ok())
        .collect()
}
