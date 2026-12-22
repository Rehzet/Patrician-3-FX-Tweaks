// Patrician III 1.13 (FX) — mod that extends the game's own options menu with more
// resolutions. The person picks their game folder; the tool reads the game's own
// files from it, always backs up what it replaces, installs, and can restore.
//
// One native program, nothing else to install. Command line (optional):
//   --instalar <carpeta del juego> [--resoluciones 1280x720,1920x1080,...] [--con-videos] [--sin-bordes] [--fps 60|75|144|...|sin-limite] [--atajos pausa=P,f12=N,...]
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
    /// Arguments that were not understood, already worded for the person.
    pub warnings: Vec<String>,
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
    let mut it = args.iter();
    while let Some(opt) = it.next() {
        // flags without a value
        if opt == "--con-videos" {
            a.extras.skip_intro = false;
            continue;
        }
        if opt == "--sin-bordes" {
            a.extras.windowed = true;
            a.extras.borderless = true;
            continue;
        }
        let known = ["--screenshot", "--self-test", "--instalar", "--make-mod", "--restaurar", "--atajos", "--resoluciones", "--fps"];
        if !known.contains(&opt.as_str()) {
            let what = if opt.starts_with('-') { "Opción desconocida" } else { "Argumento desconocido" };
            a.warnings.push(format!("{}, se ignora: {}", what, opt));
            continue;
        }
        let Some(v) = it.next() else {
            a.warnings.push(format!("Falta el valor de {}, se ignora", opt));
            break;
        };
        match opt.as_str() {
            "--screenshot" => a.shot = Some(abs(v)),
            "--self-test" => a.test = Some(abs(v)),
            "--instalar" | "--make-mod" => a.install = Some(abs(v)),
            "--restaurar" => a.restore = Some(abs(v)),
            "--fps" => {
                // --fps sin-limite, or any rate from FPS_MIN to FPS_MAX (presets keep their own byte)
                let want = v.trim().to_lowercase().replace('í', "i");
                match want.parse::<u32>() {
                    Ok(f) if (patcher::FPS_MIN..=patcher::FPS_MAX).contains(&f) => a.extras.frame_ms = patcher::frame_ms_for(f),
                    _ if want == "sin-limite" => a.extras.frame_ms = 0,
                    _ => a.warnings.push(format!(
                        "Límite de fotogramas no válido, se ignora: {} (de {} a {}, o sin-limite)",
                        v,
                        patcher::FPS_MIN,
                        patcher::FPS_MAX
                    )),
                }
            }
            "--atajos" => {
                // e.g. --atajos pausa=P,f12=N: shortcut (by the game's own key) = new key
                for part in v.split(',').filter(|s| !s.is_empty()) {
                    let (name, key) = part.split_once('=').unwrap_or((part, ""));
                    let slot = patcher::SHORTCUTS.iter().position(|(n, _, _)| n.eq_ignore_ascii_case(name.trim()));
                    match (slot, patcher::key_from_name(key)) {
                        (Some(i), Some(k)) => patcher::set_key(&mut a.extras.keys, i, k),
                        _ => a.warnings.push(format!("Atajo no válido, se ignora: {}", part)),
                    }
                }
            }
            _ => {
                // --resoluciones, e.g. 1280x720,1920x1080,2560x1440 (800 x 600 always comes first)
                let mut chosen = Vec::new();
                for part in v.split(',').filter(|s| !s.trim().is_empty()) {
                    let res = part.trim().split_once(['x', 'X']).and_then(|(w, h)| Some(Res { w: w.trim().parse().ok()?, h: h.trim().parse().ok()? }));
                    match res {
                        Some(r) => chosen.push(r),
                        None => a.warnings.push(format!("Resolución no válida (se escribe ANCHOxALTO), se ignora: {}", part.trim())),
                    }
                }
                a.entries = Some(patcher::normalize(&chosen));
            }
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
    let modes = display::supported_modes(a.install.as_deref());
    let entries = a.entries.clone().unwrap_or_else(|| display::default_entries(&modes));
    let r = if let Some(dir) = &a.install {
        let refused = display::refused(&modes, &entries);
        let big = display::too_big_for_window(&modes, &entries, a.extras.borderless);
        if a.extras.windowed && !big.is_empty() {
            patcher::Outcome {
                ok: false,
                log: vec![format!(
                    "✗ En modo ventana no cabe en tu pantalla: {}. Una ventana más grande que la pantalla bloquea el juego al cargar.",
                    big.join(", ")
                )],
            }
        } else {
            if !refused.is_empty() && !a.extras.windowed {
                println!("⚠ Tu pantalla no admite: {}. Si las eliges en el juego, puede cerrarse.", refused.join(", "));
            }
            patcher::install(dir, &entries, a.extras)
        }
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
    let cli = a.install.is_some() || a.restore.is_some();
    if cli || !a.warnings.is_empty() {
        attach_console();
    }
    for w in &a.warnings {
        eprintln!("⚠ {}", w);
    }
    if cli {
        std::process::exit(run_cli(&a));
    }
    let checks = a.shot.is_some() || a.test.is_some();
    let mut vp = eframe::egui::ViewportBuilder::default()
        .with_title("Patrician III · Tweaks")
        .with_inner_size([760.0, 720.0])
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
