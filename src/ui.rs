//! The tool's window: game folder (mandatory), resolution list, install / restore,
//! the crash warning and a log. Also runs the checks (--screenshot, --self-test).

use crate::patcher::{self, r, Extras, Outcome, Res};
use crate::{display, theme, Args, WARNING};
use eframe::egui::{
    self, text::LayoutJob, Color32, CornerRadius, FontId, Margin, RichText, ScrollArea, TextFormat, Vec2,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

const PRESETS: [Res; 15] = [
    r(1024, 768), r(1280, 720), r(1280, 800), r(1280, 1024), r(1366, 768), r(1440, 900), r(1600, 900),
    r(1680, 1050), r(1920, 1080), r(1920, 1200), r(2560, 1080), r(2560, 1440), r(2560, 1600),
    r(3440, 1440), r(3840, 2160),
];

/// height the window gains when the log is shown
const LOG_ROOM: f32 = 260.0;
/// width of each size in the list
const RES_BUTTON_W: f32 = 100.0;

/// The window's colours: neutral greys that follow the system's light/dark setting, its
/// accent for what is selected, and red for the warning and for errors.
struct Palette {
    bg: Color32,
    panel: Color32,
    log_bg: Color32,
    heading: Color32,
    text: Color32,
    log_text: Color32,
    log_bold: Color32,
    warn_bg: Color32,
    warn_text: Color32,
    red: Color32,
    green: Color32,
    /// warnings in the log
    orange: Color32,
    /// sizes the screen doesn't accept
    dim: Color32,
    accent: Color32,
}

static PALETTE: OnceLock<Palette> = OnceLock::new();

fn pal() -> &'static Palette {
    PALETTE.get_or_init(|| palette(&theme::read()))
}

fn palette(t: &theme::SystemTheme) -> Palette {
    let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    if t.dark {
        Palette {
            bg: rgb(0x242424),
            panel: rgb(0x303030),
            log_bg: rgb(0x1e1e1e),
            heading: rgb(0xffffff),
            text: rgb(0xdedede),
            log_text: rgb(0xdedede),
            log_bold: rgb(0xffffff),
            warn_bg: rgb(0x8f1d24),
            warn_text: rgb(0xffffff),
            red: rgb(0xff7b63),
            green: rgb(0x8ff0a4),
            orange: rgb(0xffa348),
            dim: rgb(0x8a8a8a),
            accent: t.accent.unwrap_or(rgb(0x3584e4)),
        }
    } else {
        Palette {
            bg: rgb(0xfafafa),
            panel: rgb(0xebebeb),
            log_bg: rgb(0xffffff),
            heading: rgb(0x000000),
            text: rgb(0x2e2e2e),
            log_text: rgb(0x2e2e2e),
            log_bold: rgb(0x000000),
            warn_bg: rgb(0xc01c28),
            warn_text: rgb(0xffffff),
            red: rgb(0xc01c28),
            green: rgb(0x1b7f4c),
            orange: rgb(0xc64600),
            dim: rgb(0x9a9a9a),
            accent: t.accent.unwrap_or(rgb(0x3584e4)),
        }
    }
}

/// One log line: pieces of text, each with its colour.
type LogLine = Vec<(String, Color32)>;

pub struct App {
    entries: Vec<Res>,
    /// the sizes this screen accepts (None: couldn't be read)
    modes: Option<Vec<Res>>,
    extras: Extras,
    /// the person changed the start videos / the shortcuts: choosing a folder with the
    /// mod doesn't replace them with the game's
    intro_touched: bool,
    windowed_touched: bool,
    fps_touched: bool,
    /// the rate in the "Otro" field, kept while a preset is picked
    fps_custom: u32,
    keys_touched: bool,
    game_dir: Option<PathBuf>,
    /// the chosen folder has the mod (its manifest), read when the folder or the mod changes
    mod_installed: bool,
    /// why the chosen (or searched) folder can't be used, shown in red under step 1
    folder_problem: Option<String>,
    /// the list the person picks from: (size, selected)
    items: Vec<(Res, bool)>,
    /// the two fields for a resolution of the person's own: width x height
    custom_w: String,
    custom_h: String,
    log: Vec<LogLine>,
    /// the log is hidden until the person asks for it (or something fails)
    show_log: bool,
    /// one line with how the last install / restore went, shown under the buttons
    last_result: Option<(bool, String)>,
    // checks
    shot: Option<PathBuf>,
    test: Option<PathBuf>,
    frames: u32,
    shot_slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    shot_asked: bool,
    drawn_warning: bool,
    drawn_install: bool,
    drawn_restore: bool,
    drawn_extras: bool,
    drawn_keys: bool,
    drawn_fps: bool,
    drawn_log_toggle: bool,
}

/// Usual places a local install ends up (Windows, or Wine on Linux), searched when the
/// person asks for it.
fn game_candidates() -> Vec<PathBuf> {
    let names = [
        "Patrician III - Imperio de los Mares", "Patrician III", "Patrician 3", "FX Interactive/Patrician III",
        "FX Interactive/Patrician 3", "Ascaron/Patrician III",
    ];
    let mut roots: Vec<PathBuf> =
        ["C:/Program Files (x86)", "C:/Program Files", "C:/Juegos", "C:/Games"].iter().map(PathBuf::from).collect();
    if let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        let home = PathBuf::from(home);
        for prefix in [home.join("Games/patrician3/prefix"), home.join(".wine"), home.join("Games/patrician"), home.join("Games/patricianiii/prefix")] {
            roots.push(prefix.join("drive_c/Program Files (x86)"));
            roots.push(prefix.join("drive_c/Program Files"));
            roots.push(prefix.join("drive_c/Juegos"));
        }
    }
    let mut out = Vec::new();
    for root in &roots {
        for n in names {
            out.push(root.join(n));
        }
    }
    out
}

fn find_installed_game() -> Option<PathBuf> {
    game_candidates().into_iter().find(|c| c.join("Patrician3.exe").is_file())
}

fn plain(s: impl Into<String>, c: Color32) -> LogLine {
    vec![(s.into(), c)]
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, a: Args) -> Self {
        let p = pal();
        let dark = p.bg.r() < 0x80;
        let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        visuals.panel_fill = p.bg;
        visuals.window_fill = p.bg;
        visuals.extreme_bg_color = p.log_bg;
        visuals.override_text_color = None;
        visuals.selection.bg_fill = p.accent;
        visuals.selection.stroke.color = readable_on(p.accent);
        visuals.hyperlink_color = p.accent;
        let (button, hover) = if dark { (0x454545, 0x505050) } else { (0xdadada, 0xcfcfcf) };
        let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        for (w, fill) in [
            (&mut visuals.widgets.inactive, rgb(button)),
            (&mut visuals.widgets.hovered, rgb(hover)),
            (&mut visuals.widgets.open, rgb(hover)),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.fg_stroke.color = p.text;
        }
        visuals.widgets.noninteractive.fg_stroke.color = p.text;
        // the system's light/dark setting, read once at start (theme.rs)
        let theme = if dark { egui::Theme::Dark } else { egui::Theme::Light };
        cc.egui_ctx.set_theme(theme);
        cc.egui_ctx.set_visuals_of(theme, visuals);
        set_fonts(&cc.egui_ctx);
        let modes = display::supported_modes(None);
        let mut app = App {
            entries: a.entries.unwrap_or_else(|| display::default_entries(&modes)),
            modes,
            extras: a.extras,
            intro_touched: false,
            windowed_touched: false,
            fps_touched: false,
            fps_custom: Self::custom_fps(a.extras.frame_ms, 75),
            keys_touched: false,
            game_dir: None,
            mod_installed: false,
            folder_problem: None,
            items: Vec::new(),
            custom_w: String::new(),
            custom_h: String::new(),
            log: Vec::new(),
            show_log: false,
            last_result: None,
            shot: a.shot,
            test: a.test,
            frames: 0,
            shot_slot: Arc::new(Mutex::new(None)),
            shot_asked: false,
            drawn_warning: false,
            drawn_install: false,
            drawn_restore: false,
            drawn_extras: false,
            drawn_keys: false,
            drawn_fps: false,
            drawn_log_toggle: false,
        };
        app.fill_list();
        app.log.push(vec![
            ("Listo.".into(), pal().log_bold),
            (" 1) Elige la carpeta donde está instalado el juego. 2) Marca las resoluciones. 3) Pulsa «Instalar».".into(), pal().log_text),
        ]);
        app
    }

    // ------------------------------------------------------------ state

    fn fill_list(&mut self) {
        let mut sizes: Vec<Res> = PRESETS.to_vec();
        for e in &self.entries {
            if *e != r(800, 600) && !sizes.contains(e) {
                sizes.push(*e);
            }
        }
        sizes.sort();
        self.items = sizes.into_iter().map(|v| (v, self.entries.contains(&v))).collect();
        self.list_changed();
    }

    fn list_changed(&mut self) {
        let chosen: Vec<Res> = self.items.iter().filter(|(_, s)| *s).map(|(v, _)| *v).collect();
        self.entries = patcher::normalize(&chosen);
    }

    fn add_resolution(&mut self, w: u32, h: u32) {
        let mut chosen = self.entries.clone();
        chosen.push(r(w, h));
        self.entries = patcher::normalize(&chosen);
        self.fill_list();
    }

    /// The resolution typed in the two fields, if both numbers are in range.
    fn custom_res(&self) -> Option<Res> {
        let w = self.custom_w.parse::<u32>().ok().filter(|w| (patcher::MIN_W..=patcher::MAX_W).contains(w))?;
        let h = self.custom_h.parse::<u32>().ok().filter(|h| (patcher::MIN_H..=patcher::MAX_H).contains(h))?;
        Some(r(w, h))
    }

    fn add_custom(&mut self) {
        if let Some(v) = self.custom_res() {
            self.add_resolution(v.w, v.h);
            self.custom_w.clear();
            self.custom_h.clear();
        }
    }

    /// One number field: digits only, centred, red once it is left with a number out of
    /// range. Returns true when Enter was pressed in it.
    fn number_field(ui: &mut egui::Ui, text: &mut String, hint: &str, min: u32, max: u32) -> bool {
        let id = ui.make_persistent_id(hint);
        let focused = ui.memory(|m| m.has_focus(id));
        let bad = !text.is_empty() && !focused && !text.parse::<u32>().map(|v| (min..=max).contains(&v)).unwrap_or(false);
        let resp = ui.add(
            egui::TextEdit::singleline(text)
                .id(id)
                .hint_text(hint)
                .char_limit(4)
                .desired_width(64.0)
                .align(egui::Align2::CENTER_CENTER)
                .text_color_opt(bad.then_some(pal().red)),
        );
        if resp.changed() {
            text.retain(|c| c.is_ascii_digit());
        }
        resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
    }

    /// Pick exactly these sizes (besides 800 x 600), as a person would in the list.
    fn choose(&mut self, sizes: &[Res]) {
        for (v, s) in &mut self.items {
            *s = sizes.contains(v);
        }
        self.list_changed();
    }

    fn choose_game_dir(&mut self, path: &Path) {
        if !path.join("Patrician3.exe").is_file() {
            let msg = format!("No se ha encontrado Patrician3.exe en «{}». Elige la carpeta donde está instalado el juego.", path.display());
            self.log.push(plain(msg.clone(), pal().red));
            self.game_dir = None;
            self.mod_installed = false;
            self.folder_problem = Some(msg);
            return;
        }
        self.game_dir = Some(path.to_path_buf());
        // its Wine prefix may use another driver, with other full-screen sizes: those
        // the screen doesn't accept there come unticked, as at start
        let modes = display::supported_modes(Some(path));
        if modes != self.modes {
            self.modes = modes;
            let refused: Vec<Res> = self.entries.iter().copied().filter(|&v| v != r(800, 600) && !display::accepts(&self.modes, v)).collect();
            for (v, s) in &mut self.items {
                if refused.contains(v) {
                    *s = false;
                }
            }
            self.list_changed();
        }
        self.folder_problem = patcher::check_game(path).err();
        match &self.folder_problem {
            None => self.log.push(plain(format!("✓ Carpeta del juego: {}", path.display()), pal().green)),
            Some(e) => self.log.push(plain(format!("✗ {} ({})", e, path.display()), pal().red)),
        }
        // start from the optional features already in the game (the defaults without the
        // mod), but for those the person already changed
        self.refresh_installed();
        let installed = self.mod_installed;
        let got = if installed {
            patcher::installed_extras(&patcher::read(&path.join("Patrician3.exe")))
        } else {
            Extras::default()
        };
        if !self.intro_touched {
            self.extras.skip_intro = got.skip_intro;
        }
        if !self.windowed_touched {
            self.extras.windowed = got.windowed;
            // window mode is always borderless now
            self.extras.borderless = got.windowed;
        }
        if !self.fps_touched {
            self.extras.frame_ms = got.frame_ms;
            self.fps_custom = Self::custom_fps(got.frame_ms, self.fps_custom);
        }
        if !self.keys_touched {
            self.extras.keys = got.keys;
        }
        if installed {
            self.log.push(plain(
                "Esta carpeta ya tiene el mod instalado. Puedes reinstalar con otra lista u otras funciones extra, o restaurar los originales.",
                pal().log_text,
            ));
        }
    }

    fn refresh_installed(&mut self) {
        self.mod_installed = self.game_dir.as_deref().map(patcher::is_installed).unwrap_or(false);
    }

    fn log_result(&mut self, r: &Outcome) {
        for line in &r.log {
            let c = if line.starts_with('✗') {
                pal().red
            } else if line.starts_with(['!', '⚠']) {
                pal().orange
            } else {
                pal().log_text
            };
            self.log.push(plain(line.clone(), c));
        }
        // the summary under the buttons: the «Instalado» / «Restaurado» line, or the first ✗ one
        let summary = if r.ok {
            r.log
                .iter()
                .find(|l| l.starts_with("✓ Instalado") || l.starts_with("✓ Restaurado"))
                .or_else(|| r.log.iter().rev().find(|l| l.starts_with('✓')))
        } else {
            r.log.iter().find(|l| l.starts_with('✗'))
        };
        let text = summary.map(|l| l.trim_start_matches(['✓', '✗']).trim().to_string()).unwrap_or_default();
        self.last_result = Some((r.ok, text));
        if !r.ok {
            // the details are in the log
            self.show_log = true;
        }
    }

    fn install(&mut self) -> Outcome {
        let Some(dir) = self.game_dir.clone() else {
            return Outcome { ok: false, log: vec!["✗ Elige primero la carpeta del juego.".into()] };
        };
        self.log.push(plain("", pal().log_text));
        self.log.push(plain("Instalando…", pal().log_bold));
        let refused = display::refused(&self.modes, &self.entries);
        if !refused.is_empty() && !self.extras.windowed {
            self.log.push(plain(
                format!("⚠ Tu pantalla no admite: {}. Si las eliges en el juego, puede cerrarse.", refused.join(", ")),
                pal().orange,
            ));
        }
        let r = patcher::install(&dir, &self.entries, self.extras);
        self.refresh_installed();
        self.log_result(&r);
        if r.ok {
            let m_key = patcher::key_name(self.extras.keys[patcher::M]);
            self.log.push(vec![
                ("Hecho.".into(), pal().green),
                (format!(" En el juego, Opciones → Resolución de pantalla: los botones − y + recorren toda la lista. Se aplica al empezar o cargar una partida. La tecla {} abre la carta de navegación.", m_key), pal().green),
            ]);
            self.log.push(plain(WARNING, pal().orange));
        }
        r
    }

    fn restore(&mut self) -> Outcome {
        let Some(dir) = self.game_dir.clone() else {
            return Outcome { ok: false, log: vec!["✗ Elige primero la carpeta del juego.".into()] };
        };
        self.log.push(plain("", pal().log_text));
        self.log.push(plain("Restaurando los originales…", pal().log_bold));
        let r = patcher::restore(&dir);
        self.refresh_installed();
        self.log_result(&r);
        r
    }

    // ------------------------------------------------------------ drawing

    fn heading(ui: &mut egui::Ui, s: &str) {
        ui.label(RichText::new(s).size(19.0).family(bold()).color(pal().heading));
    }

    /// the rate to show in the "Otro" field: the installed one when it isn't a preset
    fn custom_fps(frame_ms: u8, keep: u32) -> u32 {
        if patcher::FPS_CHOICES.iter().any(|c| c.0 == frame_ms) { keep } else { patcher::fps_of(frame_ms) }
    }

    fn label(ui: &mut egui::Ui, s: &str) {
        ui.add(egui::Label::new(RichText::new(s).color(pal().text)).wrap());
    }

    fn panel(c: Color32) -> egui::Frame {
        egui::Frame::new().fill(c).corner_radius(CornerRadius::same(4)).inner_margin(Margin::same(12))
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
        ui.label(RichText::new("Patrician III · Tweaks").size(30.0).family(extra_bold()).color(pal().heading));
        Self::label(ui, "Solo para Patrician III 1.13, versión de FX en español.");
        let warning = format!("⚠ {}", WARNING);
        Self::panel(pal().warn_bg).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(&warning).color(pal().warn_text)).wrap());
        });
        self.drawn_warning = warning.contains("se cierre de golpe");

        let body_h = ui.available_height();
        Self::panel(pal().panel).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.show_log {
                // the log takes the rest of the window
                ui.set_height(body_h - 24.0);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                self.steps(ui);
            });
        });
    }

    /// Step 1's box: which game folder is in use and whether the mod can go there.
    fn folder_status(&mut self, ui: &mut egui::Ui) {
        Self::panel(pal().log_bg).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            if let Some(problem) = &self.folder_problem {
                ui.add(egui::Label::new(RichText::new(format!("❌ {}", problem)).size(15.0).color(pal().red)).wrap());
                if let Some(d) = &self.game_dir {
                    ui.add(egui::Label::new(RichText::new(d.display().to_string()).color(pal().text)).wrap());
                }
            } else if let Some(d) = &self.game_dir {
                ui.label(RichText::new("✔ Patrician III 1.13 (FX) listo").size(15.0).color(pal().green));
                ui.add(egui::Label::new(RichText::new(d.display().to_string()).color(pal().text)).wrap());
                let mod_state = if self.mod_installed {
                    "Con el mod instalado: puedes reinstalar con otros ajustes o restaurar los originales."
                } else {
                    "Todavía sin el mod."
                };
                ui.label(RichText::new(mod_state).color(pal().log_text));
            } else {
                Self::label(ui, "Todavía no has elegido la carpeta del juego.");
            }
        });
    }

    fn steps(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Carpeta del juego");
        self.folder_status(ui);
        ui.horizontal(|ui| {
            if ui.button("Elegir carpeta del juego…").clicked() {
                if let Some(p) = rfd::FileDialog::new()
                    .set_title("Elige la carpeta del juego")
                    .pick_folder()
                {
                    self.choose_game_dir(&p);
                }
            }
            if ui.button("Buscar automáticamente").clicked() {
                match find_installed_game() {
                    Some(found) => self.choose_game_dir(&found),
                    None => {
                        let msg = "No he encontrado el juego en los sitios habituales. Elige la carpeta a mano con «Elegir carpeta del juego…».";
                        self.log.push(plain(msg, pal().red));
                        self.game_dir = None;
                        self.mod_installed = false;
                        self.folder_problem = Some(msg.into());
                    }
                }
            }
        });

        Self::heading(ui, "Resoluciones del menú");
        match &self.modes {
            Some(_) => Self::label(
                ui,
                "Las que tu pantalla no admite salen apagadas y vienen sin marcar: si las eliges en el juego, puede cerrarse.",
            ),
            None => Self::label(
                ui,
                "No he podido saber qué resoluciones admite tu pantalla: marca solo las que sepas que admite.",
            ),
        }
        if self.extras.windowed && self.modes.is_some() {
            Self::label(ui, "Sin bordes, las que son más grandes que tu pantalla salen apagadas: más abajo, en «Pantalla», se explica por qué.");
        }
        let mut changed = false;
        let modes = self.modes.clone();
        let windowed = self.extras.windowed;
        let borderless = self.extras.borderless;
        Self::panel(pal().log_bg).inner_margin(Margin::same(6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical().id_salt("lista").max_height(130.0).show(ui, |ui| {
                // same width for every size, whatever the window's width: they wrap
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for (v, sel) in self.items.iter_mut() {
                        let ok = display::usable(&modes, *v, windowed, borderless);
                        let mut text = RichText::new(format!("{} x {}", v.w, v.h));
                        if !ok {
                            text = text.color(pal().dim);
                        }
                        let mut resp = ui.add_sized([RES_BUTTON_W, 22.0], egui::Button::selectable(*sel, text));
                        if !ok {
                            resp = resp.on_hover_text(if windowed {
                                "Es más grande que tu pantalla: el juego se quedaría bloqueado al cargar."
                            } else {
                                "Tu pantalla no admite esta resolución: si la eliges en el juego, puede cerrarse."
                            });
                        }
                        if resp.clicked() {
                            *sel = !*sel;
                            changed = true;
                        }
                    }
                });
            });
        });
        if changed {
            self.list_changed();
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new("Nueva resolución:").color(pal().text));
            let enter_w = Self::number_field(ui, &mut self.custom_w, "ancho", patcher::MIN_W, patcher::MAX_W);
            ui.label(RichText::new("×").size(16.0).color(pal().text));
            let enter_h = Self::number_field(ui, &mut self.custom_h, "alto", patcher::MIN_H, patcher::MAX_H);
            let add = ui
                .add_enabled(self.custom_res().is_some(), egui::Button::new("Añadir a la lista"))
                .on_disabled_hover_text(format!(
                    "Ancho de {} a {} y alto de {} a {}",
                    patcher::MIN_W,
                    patcher::MAX_W,
                    patcher::MIN_H,
                    patcher::MAX_H
                ));
            if add.clicked() || enter_w || enter_h {
                self.add_custom();
            }
        });

        Self::heading(ui, "Funciones extra");
        if ui
            .checkbox(&mut self.extras.skip_intro, RichText::new("Saltar los vídeos de inicio").color(pal().text))
            .changed()
        {
            self.intro_touched = true;
        }
        self.drawn_extras = true;

        Self::heading(ui, "Pantalla");
        let before = (self.extras.windowed, self.extras.borderless);
        let mut mode = before;
        ui.horizontal(|ui| {
            ui.radio_value(&mut mode, (false, false), RichText::new("Pantalla completa").color(pal().text));
            ui.radio_value(&mut mode, (true, true), RichText::new("Ventana sin bordes").color(pal().text));
        });
        if mode != before {
            (self.extras.windowed, self.extras.borderless) = mode;
            self.windowed_touched = true;
            if mode.0 {
                // a window bigger than the screen hangs the game: untick those
                let modes = self.modes.clone();
                for (v, s) in &mut self.items {
                    if !display::fits_window(&modes, *v, mode.1) {
                        *s = false;
                    }
                }
                self.list_changed();
            }
        }
        let screen = display::screen_size(&self.modes).map(|s| format!("{} x {}", s.w, s.h));
        match (self.extras.windowed, self.extras.borderless, &screen) {
            (false, _, _) => Self::label(ui, "El juego cambia la pantalla a la resolución elegida."),
            (true, _, Some(s)) => Self::label(
                ui,
                &format!(
                    "El juego va en una ventana sin título ni borde, centrada, sin cambiar la pantalla. Puede ser tan grande como tu pantalla ({}), pero no más: con una ventana más grande que la pantalla, el juego no puede dibujar la partida y se queda parado en la pantalla de carga. Por eso las resoluciones mayores salen apagadas.",
                    s
                ),
            ),
            (true, _, None) => Self::label(
                ui,
                "El juego va en una ventana sin título ni borde, centrada, sin cambiar la pantalla. Elige una resolución que no sea más grande que tu pantalla: con una ventana mayor, el juego se queda parado en la pantalla de carga.",
            ),
        }

        ui.horizontal(|ui| {
            ui.label(RichText::new("Fotogramas por segundo:").color(pal().text));
            for (ms, name) in patcher::FPS_CHOICES {
                if ui.radio_value(&mut self.extras.frame_ms, ms, RichText::new(name).color(pal().text)).changed() {
                    self.fps_touched = true;
                }
            }
            let custom = !patcher::FPS_CHOICES.iter().any(|c| c.0 == self.extras.frame_ms);
            if ui.radio(custom, RichText::new("Otro:").color(pal().text)).clicked() && !custom {
                self.extras.frame_ms = patcher::frame_ms_for(self.fps_custom);
                self.fps_touched = true;
            }
            let field = egui::DragValue::new(&mut self.fps_custom).range(patcher::FPS_MIN..=patcher::FPS_MAX);
            if ui.add(field).changed() {
                self.extras.frame_ms = patcher::frame_ms_for(self.fps_custom);
                self.fps_touched = true;
            }
            // whole ms per frame: say what the game will really get
            let real = patcher::fps_of(patcher::frame_ms_for(self.fps_custom));
            if real != self.fps_custom {
                ui.label(RichText::new(format!("≈{}", real)).color(pal().text));
            }
        });
        Self::label(ui, "El juego viene limitado a 50. Con más, el movimiento del mapa va más suave.");
        self.drawn_fps = true;

        Self::heading(ui, "Atajos de teclado");
        let choices = patcher::key_choices();
        egui::Grid::new("atajos").num_columns(5).spacing([12.0, 6.0]).show(ui, |ui| {
            for (i, (_, _, what)) in patcher::SHORTCUTS.iter().enumerate() {
                ui.label(RichText::new(*what).color(pal().text));
                let mut key = self.extras.keys[i];
                egui::ComboBox::from_id_salt(("atajo", i))
                    .width(90.0)
                    .selected_text(patcher::key_name(key))
                    .show_ui(ui, |ui| {
                        for &k in &choices {
                            ui.selectable_value(&mut key, k, patcher::key_name(k));
                        }
                    });
                if key != self.extras.keys[i] {
                    patcher::set_key(&mut self.extras.keys, i, key);
                    self.keys_touched = true;
                }
                if i % 2 == 1 {
                    ui.end_row();
                } else {
                    // an empty cell between the two columns (a grid can't take add_space)
                    ui.allocate_space(Vec2::ZERO);
                }
            }
        });
        if ui.button("Restablecer atajos").clicked() {
            self.extras.keys = patcher::DEFAULT_KEYS;
            self.keys_touched = true;
        }
        self.drawn_keys = true;

        Self::heading(ui, "Instalar o deshacer");
        Self::label(
            ui,
            &format!(
                "Antes de cambiar nada se guarda una copia de los archivos originales en la carpeta «{}» dentro del juego. Si no se puede hacer la copia, no se instala.",
                patcher::BACKUP_DIR
            ),
        );
        let mut bad = patcher::validate(&self.entries);
        if bad.is_empty() {
            bad = patcher::validate_keys(&self.extras.keys);
        }
        if bad.is_empty() && self.extras.windowed {
            let big = display::too_big_for_window(&self.modes, &self.entries, self.extras.borderless);
            if !big.is_empty() {
                bad = format!("En modo ventana no cabe: {}", big.join(", "));
            }
        }
        let can_install = bad.is_empty() && self.game_dir.is_some() && self.folder_problem.is_none();
        let install_text = if !bad.is_empty() {
            bad
        } else if self.game_dir.is_none() {
            "Elige primero la carpeta del juego".to_string()
        } else if self.folder_problem.is_some() {
            "Elige otra carpeta del juego".to_string()
        } else {
            "Instalar en el juego".to_string()
        };
        let can_restore = self.mod_installed;
        ui.horizontal(|ui| {
            let restore_w = 190.0;
            let iw = (ui.available_width() - restore_w - 8.0).max(120.0);
            let ib = ui.add_enabled(
                can_install,
                egui::Button::new(RichText::new(install_text).size(19.0).family(bold()).color(readable_on(pal().accent)))
                    .fill(pal().accent)
                    .min_size(Vec2::new(iw, 44.0)),
            );
            self.drawn_install = true;
            if ib.clicked() {
                self.install();
            }
            let rb = ui.add_enabled(
                can_restore,
                egui::Button::new("Restaurar originales").min_size(Vec2::new(restore_w, 44.0)),
            );
            self.drawn_restore = true;
            if rb.clicked() {
                self.restore();
            }
        });

        if let Some((ok, text)) = &self.last_result {
            let (mark, color) = if *ok { ("✔", pal().green) } else { ("❌", pal().red) };
            ui.add(egui::Label::new(RichText::new(format!("{} {}", mark, text)).size(15.0).color(color)).wrap());
        }
        let toggle = if self.show_log { "Ocultar registro ▴" } else { "Mostrar registro ▾" };
        if ui.button(toggle).clicked() {
            self.show_log = !self.show_log;
            // grow or shrink the window by the log's room (a tiling window manager may ignore
            // it). viewport_rect, not inner_rect: Wayland gives no window position, so
            // inner_rect is always None there
            let size = ui.ctx().viewport_rect().size();
            let dh = if self.show_log { LOG_ROOM } else { -LOG_ROOM };
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(size.x, size.y + dh)));
        }
        self.drawn_log_toggle = true;
        if !self.show_log {
            return;
        }
        Self::panel(pal().log_bg).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height((ui.available_height() - 4.0).max(160.0));
            ScrollArea::vertical().id_salt("registro").stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                for line in &self.log {
                    let mut job = LayoutJob::default();
                    for (s, c) in line {
                        // ✓/✗ drawn with the marks the built-in fonts have
                        let s = s.replace('✓', "✔").replace('✗', "❌");
                        job.append(&s, 0.0, TextFormat { font_id: FontId::proportional(14.0), color: *c, ..Default::default() });
                    }
                    job.wrap.max_width = ui.available_width();
                    ui.label(job);
                }
            });
        });
    }

    // ------------------------------------------------------------ checks

    /// A small stand-in game folder for the self-test, made from the local copies in
    /// originales/ (kept out of the repository): the program plus loose scripts/images.
    fn make_test_game() -> Option<PathBuf> {
        let base = project_dir();
        let src = base.join("originales");
        let dst = base.join("salida").join("autoprueba_juego");
        if patcher::is_installed(&dst) {
            patcher::restore(&dst);
        }
        if !src.join("Patrician3.exe").is_file() {
            return None;
        }
        let mut files = vec!["Patrician3.exe".to_string()];
        for sub in ["scripts", "images"] {
            if let Ok(rd) = std::fs::read_dir(src.join(sub)) {
                let mut names: Vec<String> = rd
                    .flatten()
                    .filter(|f| f.path().is_file())
                    .map(|f| format!("{}/{}", sub, f.file_name().to_string_lossy()))
                    .collect();
                names.sort();
                files.extend(names);
            }
        }
        for rel in &files {
            patcher::write(&patcher::join(&dst, rel), &patcher::read(&patcher::join(&src, rel)));
        }
        Some(dst)
    }

    fn run_self_test(&mut self) {
        let mut steps = Vec::new();
        let tg = Self::make_test_game();
        let original_exe = tg.as_ref().map(|t| patcher::sha256(&patcher::read(&t.join("Patrician3.exe")))).unwrap_or_default();
        // move: choose the game folder and a set of resolutions, as a person would
        // a folder without the game first: red, nothing chosen
        if let Some(t) = &tg {
            self.choose_game_dir(&t.join("scripts"));
        }
        let wrong_folder_ok = self.game_dir.is_none() && self.folder_problem.is_some();
        if let Some(t) = &tg {
            self.choose_game_dir(t);
        }
        let folder_ok = wrong_folder_ok && self.folder_problem.is_none();
        // a resolution of their own, typed in the two fields (one out of range first)
        self.custom_w = "500".into();
        self.custom_h = "950".into();
        let rejected = self.custom_res().is_none();
        self.custom_w = "1700".into();
        self.add_custom();
        let custom_ok = rejected
            && self.entries.contains(&r(1700, 950))
            && self.items.iter().any(|(v, s)| *v == r(1700, 950) && *s)
            && self.custom_w.is_empty()
            && self.custom_h.is_empty();
        self.choose(&[r(1280, 720), r(1366, 768), r(1600, 900), r(1920, 1080), r(2560, 1440), r(3440, 1440)]);
        let labels = patcher::menu_labels(&self.entries);
        let can_install = patcher::validate(&self.entries).is_empty() && self.game_dir.is_some();
        steps.push(serde_json::json!({
            "step": "move",
            "passed": custom_ok && folder_ok && tg.is_some() && self.game_dir == tg && self.entries.len() == 7 && labels.get(6).map(|s| s.as_str()) == Some("3440 x 1440") && can_install,
            "detail": format!(
                "escribió 500 × 950 (rechazada) y 1700 × 950 (añadida: {}); carpeta sin el juego rechazada y carpeta del juego de prueba aceptada: {}; eligió 6 resoluciones; menú: {}",
                custom_ok,
                folder_ok,
                labels.join(", ")
            ),
        }));

        // act: install (mandatory backup), check the game files, then restore the originals
        let mut ok = false;
        let mut detail = "sin carpeta de prueba (falta originales/)".to_string();
        if let Some(t) = tg.clone() {
            let r = self.install();
            // the one-line summary under the buttons, with the log still hidden
            let summary_ok = matches!(&self.last_result, Some((true, t)) if t.starts_with("Instalado")) && !self.show_log;
            let v = patcher::verify_exe(&patcher::read(&t.join("Patrician3.exe")), &self.entries, self.extras);
            let m = patcher::read_manifest(&t);
            let backup_exe = patcher::sha256(&patcher::read(&t.join(patcher::BACKUP_DIR).join("Patrician3.exe")));
            let accel = String::from_utf8_lossy(&patcher::read(&t.join("scripts").join("accelMap.ini"))).into_owned();
            let map = patcher::bmp_info(&patcher::read(&t.join("images").join("Vollansichtskarte_3440x1440.bmp")));
            let state = |k: &str| m.get(k).map(|s| s.as_str()).unwrap_or("");
            let installed = r.ok
                && summary_ok
                && v.ok
                && v.count == 7
                && state("Patrician3.exe") == "copiado"
                && state("images/Vollansichtskarte_3440x1440.bmp") == "nuevo"
                && backup_exe == original_exe
                && patcher::ini_value(&accel, "SCREEN9", "Size") == "3440 1440"
                && map.map(|b| b.w) == Some(3440);
            // reinstall with the extras unticked: the game keeps its own bytes there
            // and with other keys: Pause on P, F12's map on N
            self.extras.skip_intro = false;
            self.extras.windowed = true;
            self.extras.borderless = true;
            self.extras.frame_ms = patcher::frame_ms_for(75);
            self.extras.keys[patcher::PAUSE] = b'P';
            self.extras.keys[patcher::F12] = b'N';
            // and without 3440 x 1440: its map goes away
            let all_entries = self.entries.clone();
            self.entries.retain(|e| (e.w, e.h) != (3440, 1440));
            let r2 = self.install();
            let m2 = patcher::read_manifest(&t);
            let map_dropped = r2.ok
                && !t.join("images").join("Vollansichtskarte_3440x1440.bmp").exists()
                && !m2.contains_key("images/Vollansichtskarte_3440x1440.bmp")
                && self.entries[1..].iter().all(|e| m2.get(&format!("images/{}", patcher::map_image_name(e.w, e.h))).map(|s| s.as_str()) == Some("nuevo"));
            let exe2 = patcher::read(&t.join("Patrician3.exe"));
            let v2 = patcher::verify_exe(&exe2, &self.entries, self.extras);
            let got2 = patcher::installed_extras(&exe2);
            let without_intro = r2.ok && v2.ok && !got2.skip_intro;
            let windowed = r2.ok && v2.ok && got2.windowed && got2.borderless && !v.extras.windowed && !v.extras.borderless;
            let fps75 = r2.ok && v2.ok && got2.frame_ms == 13 && v.extras.frame_ms == patcher::FPS_ORIG;
            let keys_moved = r2.ok && v2.ok && got2.keys[patcher::PAUSE] == b'P' && got2.keys[patcher::F12] == b'N';
            self.extras.skip_intro = true;
            self.extras.windowed = false;
            self.extras.borderless = false;
            self.extras.frame_ms = patcher::FPS_ORIG;
            self.extras.keys = patcher::DEFAULT_KEYS;
            self.entries = all_entries;
            let rr = self.restore();
            let back = patcher::sha256(&patcher::read(&t.join("Patrician3.exe")));
            let restored = rr.ok
                && back == original_exe
                && !t.join("images").join("Vollansichtskarte_3440x1440.bmp").exists()
                && !patcher::is_installed(&t);
            ok = installed && v.extras.skip_intro && without_intro && windowed && fps75 && keys_moved && map_dropped && restored;
            detail = format!(
                "instalado con copia de seguridad ({} archivos en la lista, exe original guardado: {}), {} entradas en el menú, sin vídeos de inicio {}; reinstalado con vídeos: {}, en ventana sin bordes: {}, a 75 FPS: {}, atajos Pausa → P y F12 → N: {}, sin 3440 x 1440 y su mapa borrado: {}; restaurado: exe original {}, archivos añadidos borrados {}",
                m.len(),
                backup_exe == original_exe,
                v.count,
                v.extras.skip_intro,
                without_intro,
                windowed,
                fps75,
                keys_moved,
                map_dropped,
                back == original_exe,
                restored
            );
        }
        steps.push(serde_json::json!({"step": "act", "passed": ok, "detail": detail}));

        let hud_ok = self.drawn_log_toggle && self.drawn_extras && self.drawn_keys && self.drawn_fps && self.drawn_warning && self.drawn_install && self.drawn_restore;
        steps.push(serde_json::json!({
            "step": "hud",
            "passed": hud_ok,
            "detail": "aviso de resoluciones incompatibles, carpeta, lista, funciones extra, atajos, Instalar, Restaurar y botón del registro",
        }));

        if let Some(path) = self.test.take() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let json = serde_json::json!({"version": 1, "steps": steps});
            let _ = std::fs::write(&path, serde_json::to_string_pretty(&json).unwrap_or_default());
        }
        // back to a clean window for the picture
        self.game_dir = None;
        self.mod_installed = false;
        self.folder_problem = None;
        self.last_result = None;
        self.show_log = false;
        self.entries = display::default_entries(&self.modes);
        self.extras = Extras::default();
        self.intro_touched = false;
        self.windowed_touched = false;
        self.fps_touched = false;
        self.fps_custom = 75;
        self.keys_touched = false;
        self.fill_list();
    }

    fn checks(&mut self, ctx: &egui::Context) {
        if self.shot.is_none() && self.test.is_none() {
            return;
        }
        ctx.request_repaint();
        self.frames += 1;
        if self.test.is_some() && self.frames == 30 {
            self.run_self_test();
            if self.shot.is_none() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        if self.shot.is_some() && self.frames >= 120 && !self.shot_asked {
            self.shot_asked = true;
            let slot = self.shot_slot.clone();
            let c = ctx.clone();
            ctx.request_screenshot(move |img| {
                *slot.lock().unwrap() = Some(img);
                c.request_repaint();
            });
        }
        let img = self.shot_slot.lock().unwrap().take();
        if let (Some(img), Some(path)) = (img, self.shot.clone()) {
            save_png(&img, &path);
            self.shot = None;
            if self.test.is_none() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

/// Alegreya (SIL OFL, assets/fuentes/) for all text: Regular for the body, Bold and ExtraBold
/// for headings. It is cut down to Latin, so every built-in font (Hack has →, the emoji
/// fonts have ✔ ❌ ⚠) comes after it as a fallback.
fn set_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let builtin: Vec<String> = fonts.font_data.keys().cloned().collect();
    let alegreya = [
        ("Alegreya-Regular", &include_bytes!("../assets/fuentes/Alegreya-Regular.ttf")[..]),
        ("Alegreya-Bold", &include_bytes!("../assets/fuentes/Alegreya-Bold.ttf")[..]),
        ("Alegreya-ExtraBold", &include_bytes!("../assets/fuentes/Alegreya-ExtraBold.ttf")[..]),
    ];
    for (name, bytes) in alegreya {
        fonts.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_static(bytes)));
    }
    fonts.families.insert(egui::FontFamily::Proportional, vec!["Alegreya-Regular".to_owned()]);
    fonts.families.insert(bold(), vec!["Alegreya-Bold".to_owned()]);
    fonts.families.insert(extra_bold(), vec!["Alegreya-ExtraBold".to_owned()]);
    for family in [egui::FontFamily::Proportional, bold(), extra_bold()] {
        fonts.families.get_mut(&family).unwrap().extend(builtin.iter().cloned());
    }
    let mono = fonts.families.entry(egui::FontFamily::Monospace).or_default();
    for name in &builtin {
        if !mono.contains(name) {
            mono.push(name.clone());
        }
    }
    ctx.set_fonts(fonts);
    // Alegreya runs smaller than egui's default font at the same size
    ctx.all_styles_mut(|style| {
        for (text_style, size) in [(egui::TextStyle::Body, 14.5), (egui::TextStyle::Button, 14.5)] {
            style.text_styles.insert(text_style, FontId::proportional(size));
        }
    });
}

/// Black or white, whichever reads better on this colour.
fn readable_on(c: Color32) -> Color32 {
    let luma = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if luma > 160.0 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

fn bold() -> egui::FontFamily {
    egui::FontFamily::Name("bold".into())
}

fn extra_bold() -> egui::FontFamily {
    egui::FontFamily::Name("extra_bold".into())
}

/// The folder holding originales/ (for the self-test): the current folder or one of the
/// program's parent folders.
fn project_dir() -> PathBuf {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        c.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut p = exe.parent().map(Path::to_path_buf);
        while let Some(d) = p {
            c.push(d.clone());
            p = d.parent().map(Path::to_path_buf);
        }
    }
    c.iter()
        .find(|d| d.join("originales").join("Patrician3.exe").is_file())
        .or_else(|| c.iter().find(|d| d.join("Cargo.toml").is_file()))
        .cloned()
        .unwrap_or_else(|| PathBuf::from("."))
}

fn save_png(img: &egui::ColorImage, path: &Path) {
    let [w, h] = img.resolution();
    let mut raw = Vec::with_capacity(w * h * 4);
    for p in img.pixels() {
        raw.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, raw) {
        let _ = buf.save(path);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.checks(&ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal().bg).inner_margin(Margin::symmetric(16, 12)))
            .show(ui, |ui| {
                if self.show_log {
                    // the log fills the rest of the window and scrolls on its own
                    self.draw(ui);
                } else {
                    ScrollArea::vertical().id_salt("ventana").show(ui, |ui| self.draw(ui));
                }
            });
    }
}
