// Patrician III 1.13 (FX) — mod that extends the game's own options menu with more
// resolutions. The person picks their game folder; the tool reads the game's own
// files from it, always backs up what it replaces, installs, and can restore.
//
// One native program, nothing else to install. Command line (optional):
//   --instalar <carpeta del juego> [--resoluciones 1280x720,1920x1080,...] [--sin-tecla-m] [--con-videos] [--atajos pausa=P,f12=N,...]
//   --restaurar <carpeta del juego>
//   --screenshot <archivo.png>   --self-test <archivo.json>   (checks)
#![cfg_attr(windows, windows_subsystem = "windows")]

mod display;
mod patcher;
mod theme;
mod ui;

use patcher::{Extras, Res};
use std::path::{Path, PathBuf};

pub const WARNING: &str = "Atención: si en el juego eliges una resolución que no es compatible con tu monitor, es probable que se cierre de golpe. Si esto sucede, basta con abrir el juego de nuevo y elegir una resolución compatible antes de cargar una partida.";

/// What the command line asked for.
#[derive(Default)]
pub struct Args {
    pub shot: Option<PathBuf>,
    pub test: Option<PathBuf>,
    pub install: Option<PathBuf>,
    pub restore: Option<PathBuf>,
    pub entries: Option<Vec<Res>>,
    pub extras: Extras,
}

/// A relative path means the caller's folder.
fn abs(p: &str) -> PathBuf {
    let p = PathBuf::from(p);
    if p.is_absolute() {
        return p;
    }
    std::env::current_dir().map(|c| c.join(&p)).unwrap_or(p)
}

fn parse_args() -> Args {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut a = Args::default();
    for i in 0..args.len() {
        // flags without a value
        if args[i] == "--sin-tecla-m" {
            a.extras.m_key = false;
            continue;
        }
        if args[i] == "--con-videos" {
            a.extras.skip_intro = false;
            continue;
        }
        if i + 1 >= args.len() {
            break;
        }
        let v = &args[i + 1];
        match args[i].as_str() {
            "--screenshot" => a.shot = Some(abs(v)),
            "--self-test" => a.test = Some(abs(v)),
            "--instalar" | "--make-mod" => a.install = Some(abs(v)),
            "--restaurar" => a.restore = Some(abs(v)),
            "--atajos" => {
                // e.g. --atajos pausa=P,f12=N: shortcut (by the game's own key) = new key
                for part in v.split(',').filter(|s| !s.is_empty()) {
                    let (name, key) = part.split_once('=').unwrap_or((part, ""));
                    let slot = patcher::SHORTCUTS.iter().position(|(n, _)| n.eq_ignore_ascii_case(name.trim()));
                    match (slot, patcher::key_from_name(key)) {
                        (Some(i), Some(k)) => a.extras.keys[i] = k,
                        _ => eprintln!("⚠ Atajo no válido, se ignora: {}", part),
                    }
                }
            }
            "--resoluciones" => {
                // e.g. --resoluciones 1280x720,1920x1080,2560x1440 (800 x 600 always comes first)
                let mut chosen = Vec::new();
                for part in v.split(',').filter(|s| !s.is_empty()) {
                    let wh: Vec<&str> = part.trim().split('x').collect();
                    if wh.len() == 2 {
                        if let (Ok(w), Ok(h)) = (wh[0].trim().parse::<u32>(), wh[1].trim().parse::<u32>()) {
                            chosen.push(Res { w, h });
                        }
                    }
                }
                a.entries = Some(patcher::normalize(&chosen));
            }
            _ => {}
        }
    }
    a
}

/// A program built for the Windows desktop has no console of its own: borrow the one
/// it was started from, so the command line still prints its log.
#[cfg(windows)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
#[cfg(not(windows))]
fn attach_console() {}

fn run_cli(a: &Args) -> i32 {
    attach_console();
    let modes = display::supported_modes();
    let entries = a.entries.clone().unwrap_or_else(|| display::default_entries(&modes));
    let r = if let Some(dir) = &a.install {
        let refused = display::refused(&modes, &entries);
        if !refused.is_empty() {
            println!("⚠ Tu pantalla no admite: {}. Si las eliges en el juego, puede cerrarse.", refused.join(", "));
        }
        patcher::install(dir, &entries, a.extras)
    } else {
        patcher::restore(a.restore.as_deref().unwrap_or(Path::new(".")))
    };
    for line in &r.log {
        println!("{}", line);
    }
    if a.install.is_some() && r.ok {
        println!("{}", WARNING);
    }
    if r.ok {
        0
    } else {
        1
    }
}

fn main() {
    let a = parse_args();
    if a.install.is_some() || a.restore.is_some() {
        std::process::exit(run_cli(&a));
    }
    let checks = a.shot.is_some() || a.test.is_some();
    let mut vp = eframe::egui::ViewportBuilder::default()
        .with_title("Patrician III - Nuevas resoluciones")
        .with_inner_size([760.0, 640.0])
        .with_min_inner_size([600.0, 560.0]);
    if checks {
        // a check run must never take the person's focus
        vp = vp.with_active(false);
        #[cfg(windows)]
        {
            vp = vp.with_window_level(eframe::egui::WindowLevel::AlwaysOnBottom);
        }
    }
    let options = eframe::NativeOptions { viewport: vp, ..Default::default() };
    let result = eframe::run_native(
        "patrician3-resoluciones",
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, a)))),
    );
    if let Err(e) = result {
        eprintln!("No se pudo abrir la ventana: {e}");
        std::process::exit(1);
    }
}
