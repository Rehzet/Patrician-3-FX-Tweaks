//! Extends the game's own options menu (Patrician III 1.13, FX Spanish) from three
//! resolution entries to a list of up to 16. Every offset, pattern and rule here is
//! documented in DOCUMENTACION_TECNICA.md and MECHANICS.md; the new machine code is in
//! asm/cave.S and asm/menu.S (assembled bytes in asm/cave.hex and asm/menu.hex).

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const SHA_113_FX: &str = "124ea87f04fe6067e4af3767ed88957d14002994590253a8e093fdf1bb4b8b40";

pub const MIN_W: u32 = 1024;
pub const MIN_H: u32 = 720;
pub const MAX_W: u32 = 3840;
pub const MAX_H: u32 = 2160;
pub const MAX_ENTRIES: usize = 16;
pub const LABEL_ROOM: usize = 12;
pub const SIDE_PANEL_W: u32 = 284; // right-hand column
pub const TOP_ROWS: u32 = 600; // the lower-right panel starts 600 px down
pub const BAR_H: u32 = 42; // top bar height
pub const BAR_CAP: u32 = 20; // ornament kept at each end when the top bar is widened

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
pub struct Res {
    pub w: u32,
    pub h: u32,
}

pub const fn r(w: u32, h: u32) -> Res {
    Res { w, h }
}

/// The first entry stays 800 x 600: the game picks its own small layout for width 800.
pub const DEFAULT_ENTRIES: [Res; 9] = [
    r(800, 600), r(1024, 768), r(1280, 720), r(1366, 768), r(1600, 900),
    r(1920, 1080), r(1920, 1200), r(2560, 1080), r(2560, 1440),
];

// ---------------------------------------------------------------- new data area
// The tail of .rsrc (file 0x2d3840-0x2d4000, VA 0x71c840-0x71d000) is zero padding
// inside the loaded image. The mod marks .rsrc executable and puts its code and
// tables there.
pub const RSRC_VA: u32 = 0x716000;
pub const RSRC_RAW: u32 = 0x2cd000;
pub const CAVE_VA: u32 = 0x71c880;
pub const N_VA: u32 = 0x71cbfc; // number of entries
pub const TBL_VA: u32 = 0x71cc00; // {width, height} x 16
pub const LBLPTR_VA: u32 = 0x71cc80; // pointer to each menu text x 16
pub const LBLSTR_VA: u32 = 0x71ccc0; // menu texts, 12 bytes each

/// asm/cave.S assembled at 0x71c880 (772 bytes): select +0x00, next +0x27, prev +0x32,
/// available +0x3d, setdepth +0x57, arrows +0x7b, resize +0xd3, mapsec +0x13c,
/// scaleset +0x1a4, chartsize +0x243, mkey_open +0x276, mkey_close +0x2e7.
pub const CAVE_HEX: &str = include_str!("../asm/cave.hex");

pub struct Hook {
    pub va: u32,
    pub to: u32,
    pub orig: &'static str,
    pub what: &'static str,
}

/// Old functions of the menu's mode object, replaced by a jump to the new code.
pub const HOOKS: [Hook; 8] = [
    Hook { va: 0x429540, to: 0x00, orig: "8b4424045356", what: "elegir resolución (FUN_00429540)" },
    Hook { va: 0x429880, to: 0x27, orig: "8b410456be01", what: "botón + (FUN_00429880)" },
    Hook { va: 0x4298d0, to: 0x32, orig: "8b410456be01", what: "botón − (FUN_004298d0)" },
    Hook { va: 0x4296d0, to: 0x3d, orig: "8b44240485c0", what: "¿disponible? (FUN_004296d0)" },
    Hook { va: 0x4295f0, to: 0x57, orig: "8b44240453bb", what: "profundidad de color (FUN_004295f0)" },
    Hook { va: 0x429760, to: 0x7b, orig: "83ec188b4108", what: "activar botones (FUN_00429760)" },
    Hook { va: 0x450757, to: 0x13c, orig: "6a02518bcc", what: "mapa a pantalla completa: sección de accelMap.ini propia de cada resolución (FUN_00450620)" },
    Hook { va: 0x428210, to: 0x1a4, orig: "83ec08db41", what: "mapa a pantalla completa: escala uniforme y centrado (FUN_00428210)" },
];

pub struct Site {
    pub va: u32,
    pub orig: &'static str,
    pub hex: &'static str,
}

/// The five places that turn the menu index into width/height now read the table.
/// Each block is rewritten in place (same length, NOP padded).
pub const SITES: [Site; 5] = [
    Site { va: 0x44a76d, orig: "8a411f84c075", hex: "0fb6411f3b05fccb71007316ff34c500cc71008f44244cff34c504cc71008f442450909090909090909090909090909090909090909090909090909090909090909090" },
    Site { va: 0x453d56, orig: "3bf37512", hex: "3b35fccb71007316ff34f500cc71008f442418ff34f504cc71008f44241c909090909090909090909090909090909090909090909090909090909090909090909090" },
    Site { va: 0x45997b, orig: "8a411f487427", hex: "0fb6411f3b05fccb71007316ff34c500cc71008f44243cff34c504cc71008f442440909090909090909090909090909090909090909090909090909090" },
    Site { va: 0x4869e7, orig: "85c07512", hex: "3b05fccb71007316ff34c500cc71008f442448ff34c504cc71008f44244c9090909090909090909090909090909090909090909090909090909090909090909090" },
    Site { va: 0x48a9fb, orig: "3bc37512", hex: "3b05fccb71007316ff34c500cc71008f442424ff34c504cc71008f442428909090909090909090909090909090909090909090909090909090909090909090909090" },
];

pub struct Small {
    pub va: u32,
    pub orig: &'static str,
    pub new: &'static str,
    pub what: &'static str,
}

/// Every width other than 800 takes the large (1280) layout, which the new code
/// fits to the real size.
pub const SMALL_PATCHES: [Small; 15] = [
    Small { va: 0x4506b0, orig: "3d00040000", new: "3dffffffff", what: "FUN_00450620: sin diseño 1024" },
    Small { va: 0x4506c0, orig: "0f85ff010000", new: "909090909090", what: "FUN_00450620: diseño grande para cualquier ancho" },
    Small { va: 0x450bd5, orig: "3d00040000", new: "3dffffffff", what: "FUN_00450bc0: sin diseño 1024" },
    Small { va: 0x450be1, orig: "7545", new: "9090", what: "FUN_00450bc0: diseño grande para cualquier ancho" },
    Small { va: 0x450ddb, orig: "2d00040000", new: "2dffffffff", what: "FUN_00450bc0: margen de 14 px" },
    Small { va: 0x42838b, orig: "7411", new: "eb11", what: "FUN_00428260: gráfico del diseño grande" },
    Small { va: 0x485a7c, orig: "78026a00", new: "80cc7100", what: "FUN_004854d0: tabla de textos nueva" },
    // sea chart: its two scroll limits read the background size through chartsize
    // (0x71cac3), which caps it at the map's 2400 x 1800 even when the texture carries
    // a black margin for wide screens
    Small { va: 0x4751f8, orig: "e883b3f9ff", new: "e8c6782a00", what: "carta de navegación: límite de desplazamiento (FUN_00475xxx)" },
    Small { va: 0x4760e7, orig: "e894a4f9ff", new: "e8d7692a00", what: "carta de navegación: límite al centrar (0x4760a0)" },
    // full-screen map: the three places that turn world coordinates into screen ones
    // now add the centring offsets that scaleset stores (0x71cbc0..0x71cbd8)
    Small { va: 0x428db0, orig: "dc05d8d46600", new: "dc05c0cb7100", what: "FUN_00428260: x + desplazamiento (barcos)" },
    Small { va: 0x428de4, orig: "dc05d8d46600", new: "dc05c8cb7100", what: "FUN_00428260: y + desplazamiento (barcos)" },
    Small { va: 0x428e24, orig: "dc05d8d46600", new: "dc05c0cb7100", what: "FUN_00428260: x + desplazamiento (marcas)" },
    Small { va: 0x428e59, orig: "dc05d8d46600", new: "dc05c8cb7100", what: "FUN_00428260: y + desplazamiento (marcas)" },
    Small { va: 0x4284e6, orig: "dd5c2434dd442434", new: "dc05d8cb71009090", what: "FUN_00428260: y + desplazamiento (ciudades)" },
    Small { va: 0x428500, orig: "dd5c2438dd442438", new: "dc05d0cb71009090", what: "FUN_00428260: x + desplazamiento (ciudades)" },
];

/// M key: in the game screen it toggles the interactive sea chart (as clicking the sea
/// minimap does); in the full-screen map it closes it like F12. Its code (mkey_open /
/// mkey_close) is in the cave; these two jumps reach it, and F12's reads they replace
/// are there too.
pub const M_KEY_PATCHES: [Small; 2] = [
    Small { va: 0x44b0ea, orig: "a02b276e00", new: "e9071a2d00", what: "tecla M abre o cierra la carta de navegación (como el minimapa, 0x493d77)" },
    Small { va: 0x428a43, orig: "a02b276e00", new: "e91f412f00", what: "tecla M cierra el mapa a pantalla completa (como F12)" },
];

/// Skip the start videos (optional): FUN_0048a0xx looks for "/nointro" in the command
/// line (strstr at 0x48a172) and, if it is there, does not launch binkplay.exe with
/// trailer.bik and Intro_1..3.bik. The conditional jump becomes an unconditional one, so
/// the game always starts as with /nointro, however it is launched.
pub const SKIP_INTRO_PATCHES: [Small; 1] = [
    Small { va: 0x48a17c, orig: "0f8514020000", new: "e91502000090", what: "sin vídeos de inicio: siempre como con /nointro (0x48a17c)" },
];

/// Window mode (optional): at start the game sets the mode's full-screen flag
/// (0x6E2660 + 0x20) to 1 at 0x48a09c ("mov [0x6e2680],esi", esi = 1). With ebx (0)
/// the renderer's own windowed path is used: a framed window, resized by FUN_004117a0 on
/// every mode change, and no display mode change. The menu and the loading screen are
/// stretched to the chosen size inside the window, as in full screen: present
/// (asm/menu.S) follows the window's client area on the primary surface.
/// Borderless window (a variant of window mode): asm/menu.S takes the title and border
/// away and centres the window when this u32 is 1 (winsize).
pub const BORDERLESS_VA: u32 = 0x71d944;

pub const WINDOWED_PATCHES: [Small; 1] = [
    Small { va: 0x48a09c, orig: "893580266e00", new: "891d80266e00", what: "modo ventana: el juego no cambia el modo de la pantalla (0x48a09c)" },
];

/// Frame rate limit, chosen in the game's Options. FUN_00411c60 (once per frame) sleeps
/// until 20 ms have passed since the last frame ("cmp ecx,0x14" at 0x411c89 and
/// "add eax,0x14" at 0x411c90 for the sleep), so the game never goes over 50 frames a
/// second; otherwise it sleeps 1 ms (0x411ca6). Movement goes by the time between frames
/// (0x6e27e4), not by frames. fpswait (asm/menu.S, hooked at 0x411c85) waits for the
/// frame time of the rate chosen in the Options instead: the colour depth row, whose
/// index ([options + 0x164], FARBTIEFE in P2.CFG) picks FPS_CHOICES; the game always
/// uses 32-bit colour (DEPTH_PATCHES).
/// In stored order: index 0 is the game's own 50 (FARBTIEFE's default); 30 is stored
/// last and shown first (asm/menu.S dnext/dprev/arrows2 follow FPS_SHOWN).
pub const FPS_CHOICES: [(u8, &str); 11] = [
    (20, "50"), (16, "60"), (13, "75"), (11, "90"), (10, "100"), (8, "120"), (7, "144"), (6, "165"), (4, "240"),
    (0, "Sin l\u{ed}mite"), (33, "30"),
];
/// The order the Options show them in (stored indices).
pub const FPS_SHOWN: [usize; 11] = [10, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

/// The rates as the Options show them: "30, 50, … 240 y sin límite".
pub fn fps_list_text() -> String {
    let names: Vec<String> = FPS_SHOWN.iter().map(|&i| FPS_CHOICES[i].1.to_lowercase()).collect();
    let (last, rest) = names.split_last().expect("rates");
    format!("{} y {}", rest.join(", "), last)
}
/// in the mod's area: shortest frame in ms per index, the texts and their pointers
pub const FPSMS_VA: u32 = 0x71ce40;
pub const FPSSTR_VA: u32 = 0x71cdb0;
pub const FPSPTR_VA: u32 = 0x71cd80;
/// the old byte patches of 0x411c8b / 0x411c92 (tool option, never released): kept in
/// UNPATCH_REGIONS so such a program can still be rebuilt

/// The in-game table, as the program carries it.
pub fn fps_table() -> Vec<u8> {
    let mut t = Vec::new();
    for (_, name) in FPS_CHOICES.iter() {
        let mut b: Vec<u8> = name.chars().map(|c| c as u32 as u8).collect(); // Latin-1 = the game's code page here
        b.resize(LABEL_ROOM, 0);
        t.extend(b);
    }
    t
}

/// Whether a program carries the frame rate choice in the Options.
pub fn fps_in_options(d: &[u8]) -> bool {
    d.len() > FILE_SIZE_113
        && DEPTH_PATCHES.iter().all(|p| bytes_at(d, p.va, p.new.len() / 2) == hex(p.new).as_slice())
        && bytes_at(d, FPSSTR_VA, FPS_CHOICES.len() * LABEL_ROOM) == fps_table().as_slice()
        && bytes_at(d, FPSMS_VA, FPS_CHOICES.len()) == FPS_CHOICES.iter().map(|c| c.0).collect::<Vec<u8>>().as_slice()
}

/// Colour depth row → frame rate: the row's texts and title, its + and - (MENU_HOOKS),
/// and 32-bit colour wherever the game turned the row's index into 16 or 32 bits
/// (game start 0x453d9e, Options OK 0x486a28, 0x48aa43, saved settings 0x44a7b3,
/// 0x4599c1).
pub const DEPTH_PATCHES: [Small; 7] = [
    Small { va: 0x485ab6, orig: "8b148d30026a00", new: "8b148d80cd7100", what: "Opciones: la fila de profundidad de color muestra los fotogramas por segundo (0x485ab6)" },
    Small { va: 0x6a00e8, orig: "50726f66756e646964616420646520636f6c6f72000000", new: "466f746f6772616d617320706f7220736567756e646f00", what: "Opciones: «Profundidad de color» pasa a ser «Fotogramas por segundo»" },
    Small { va: 0x44a7b3, orig: "84c9", new: "eb0d", what: "siempre 32 bits de color (configuración guardada, 0x44a7b3)" },
    Small { va: 0x453d9e, orig: "3bfb", new: "eb11", what: "siempre 32 bits de color (al empezar o cargar partida, 0x453d9e)" },
    Small { va: 0x4599c1, orig: "10", new: "20", what: "siempre 32 bits de color (0x4599c1)" },
    Small { va: 0x486a28, orig: "85f6", new: "eb11", what: "siempre 32 bits de color (al pulsar OK en Opciones, 0x486a28)" },
    Small { va: 0x48aa43, orig: "3bf3", new: "eb11", what: "siempre 32 bits de color (0x48aa43)" },
];

// ---------------------------------------------------------------- shortcuts
// The game keeps one byte per virtual key at 0x6E26B0 + VK (set on key down) and each
// shortcut reads, ages and clears its own byte by absolute address. Pause is the
// exception: the game screen's key handler (0x44b360) compares the key code with 0x13.
// Rebinding a shortcut rewrites those addresses (or that immediate) for the new key.

pub const KEY_BASE: u32 = 0x6e26b0;

/// Rebindable shortcuts, by the game's own key: its name (also for --atajos), its VK and
/// what the window shows. F8 (the sea chart, which M does better) is left as it is.
pub const SHORTCUTS: [(&str, u8, &str); 6] = [
    ("Pausa", 0x13, "Pausa"),
    ("F5", 0x74, "Ciudad o barcos en la barra superior (F5)"),
    ("F6", 0x75, "Abrir información de la flota (F6)"),
    ("F7", 0x76, "Abrir correo (F7)"),
    ("F12", 0x7b, "Avance rápido (F12)"),
    ("M", 0x4d, "Abrir/cerrar mapa (M)"),
];
pub const PAUSE: usize = 0;
pub const F12: usize = 4;
pub const M: usize = 5;

/// The key chosen for each entry of SHORTCUTS.
pub type Keys = [u8; 6];
pub const DEFAULT_KEYS: Keys = [0x13, 0x74, 0x75, 0x76, 0x7b, 0x4d];

/// Where a shortcut's key is in the program.
pub struct KeySite {
    pub shortcut: usize,
    /// instruction address and its original bytes
    pub va: u32,
    pub orig: &'static str,
    /// where the key goes in the instruction: a 4-byte address, or (imm) the key itself
    pub at: u32,
    pub imm: bool,
}

const fn ks(shortcut: usize, va: u32, orig: &'static str, at: u32, imm: bool) -> KeySite {
    KeySite { shortcut, va, orig, at, imm }
}

pub const KEY_SITES: [KeySite; 15] = [
    ks(PAUSE, 0x44b76d, "83fe13", 2, true),
    ks(PAUSE, 0x44b844, "83fe13", 2, true),
    ks(PAUSE, 0x44b86d, "83fe13", 2, true),
    ks(1, 0x45420b, "a024276e00", 1, false),
    ks(1, 0x45421f, "881524276e00", 2, false),
    ks(1, 0x4542c6, "c60524276e0000", 2, false),
    ks(2, 0x44b02e, "a025276e00", 1, false),
    ks(2, 0x44b042, "881525276e00", 2, false),
    ks(2, 0x44b2ef, "c60525276e0000", 2, false),
    ks(3, 0x44b06e, "a026276e00", 1, false),
    ks(3, 0x44b082, "881526276e00", 2, false),
    ks(3, 0x44b2a5, "c60526276e0000", 2, false),
    ks(F12, 0x428a61, "880d2b276e00", 2, false),
    ks(F12, 0x44b0fe, "88152b276e00", 2, false),
    ks(F12, 0x44b292, "c6052b276e0000", 2, false),
];

/// Key addresses inside the cave (offsets from CAVE_VA): mkey_open / mkey_close.
pub const CAVE_KEY_SITES: [(usize, u32); 7] =
    [(M, 0x277), (M, 0x281), (M, 0x2e8), (M, 0x2f4), (F12, 0x2dd), (F12, 0x2ee), (F12, 0x2fa)];

/// Keys a shortcut can use: Pause, F1-F7, F9, F11, F12 and the letters but S. The others
/// already do something (digits, Esc, Enter, Tab, arrows, F8, Ctrl+S…) or, like F10,
/// don't reach the game as a normal key. Checked for letters (DOCUMENTACION_TECNICA §31.2):
/// only S is read from the key table, no key handler compares the key code with a
/// letter, and the program's only accelerator table (MFC's) uses Ctrl+C/V/X/Z.
pub fn key_choices() -> Vec<u8> {
    let mut v = vec![0x13];
    v.extend((0x70..=0x76).chain([0x78, 0x7a, 0x7b]));
    v.extend((b'A'..=b'Z').filter(|&c| c != b'S'));
    v
}

pub fn key_name(vk: u8) -> String {
    match vk {
        0x13 => "Pausa".into(),
        0x70..=0x7b => format!("F{}", vk - 0x6f),
        b'A'..=b'Z' => (vk as char).to_string(),
        _ => format!("0x{:02x}", vk),
    }
}

pub fn key_from_name(s: &str) -> Option<u8> {
    key_choices().into_iter().find(|&k| key_name(k).eq_ignore_ascii_case(s.trim()))
}

/// Why these keys can't be installed, or empty.
pub fn validate_keys(keys: &Keys) -> String {
    let choices = key_choices();
    for (i, &k) in keys.iter().enumerate() {
        if !choices.contains(&k) {
            return format!("{} no se puede usar como atajo", key_name(k));
        }
        if keys[..i].contains(&k) {
            return format!("{} está repetida en los atajos", key_name(k));
        }
    }
    String::new()
}

/// Gives shortcut i the key k; a shortcut that had k takes i's old key, so two never share one.
pub fn set_key(keys: &mut Keys, i: usize, k: u8) {
    let old = keys[i];
    for other in keys.iter_mut() {
        if *other == k {
            *other = old;
        }
    }
    keys[i] = k;
}

fn key_bytes(site: &KeySite, vk: u8) -> Vec<u8> {
    if site.imm {
        vec![vk]
    } else {
        (KEY_BASE + vk as u32).to_le_bytes().to_vec()
    }
}

/// A site's instruction as it reads with the chosen keys.
pub fn key_instruction(site: &KeySite, keys: &Keys) -> Vec<u8> {
    let mut b = hex(site.orig);
    let k = key_bytes(site, keys[site.shortcut]);
    let at = site.at as usize;
    b[at..at + k.len()].copy_from_slice(&k);
    b
}

/// The cave with the chosen keys for M and F12.
pub fn cave_bytes(keys: &Keys) -> Vec<u8> {
    let mut c = hex(CAVE_HEX);
    for &(s, off) in &CAVE_KEY_SITES {
        let o = off as usize;
        c[o..o + 4].copy_from_slice(&(KEY_BASE + keys[s] as u32).to_le_bytes());
    }
    c
}

/// Writes the chosen keys into the program.
fn put_keys(d: &mut [u8], keys: &Keys) {
    for site in &KEY_SITES {
        put(d, site.va + site.at, &key_bytes(site, keys[site.shortcut]));
    }
    put(d, CAVE_VA, &cave_bytes(keys));
}

/// The keys a program carries (defaults when it isn't patched).
pub fn installed_keys(d: &[u8]) -> Keys {
    let mut k = DEFAULT_KEYS;
    if d.len() < FILE_SIZE_113 {
        return k;
    }
    for (i, key) in k.iter_mut().enumerate() {
        if i == M {
            if has_mod_code(d) {
                let a = u32_at(bytes_at(d, CAVE_VA + CAVE_KEY_SITES[0].1, 4), 0);
                *key = a.wrapping_sub(KEY_BASE) as u8;
            }
            continue;
        }
        let Some(site) = KEY_SITES.iter().find(|s| s.shortcut == i) else { continue };
        *key = if site.imm {
            bytes_at(d, site.va + site.at, 1)[0]
        } else {
            u32_at(bytes_at(d, site.va + site.at, 4), 0).wrapping_sub(KEY_BASE) as u8
        };
    }
    k
}

/// Optional features the person can leave out, and the shortcuts' keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Extras {
    pub skip_intro: bool,
    pub windowed: bool,
    /// mirrors `windowed`: window mode is always borderless (the framed window was dropped)
    pub borderless: bool,
    pub keys: Keys,
}

impl Default for Extras {
    fn default() -> Self {
        Extras { skip_intro: true, windowed: false, borderless: false, keys: DEFAULT_KEYS }
    }
}

fn has_patches(d: &[u8], patches: &[Small]) -> bool {
    d.len() >= FILE_SIZE_113 && patches.iter().all(|p| bytes_at(d, p.va, p.new.len() / 2) == hex(p.new).as_slice())
}

fn clean_of(d: &[u8], patches: &[Small]) -> bool {
    patches.iter().all(|p| bytes_at(d, p.va, p.orig.len() / 2) == hex(p.orig).as_slice())
}

/// Which optional features a patched program carries.
pub fn installed_extras(d: &[u8]) -> Extras {
    Extras {
        skip_intro: has_patches(d, &SKIP_INTRO_PATCHES),
        windowed: has_patches(d, &WINDOWED_PATCHES),
        borderless: has_patches(d, &WINDOWED_PATCHES)
            && d.len() > FILE_SIZE_113
            && u32_at(bytes_at(d, BORDERLESS_VA, 4), 0) == 1,
        keys: installed_keys(d),
    }
}

/// Main menu at the chosen resolution (asm/menu.S, assembled at 0x71d000 in the 0x1000
/// bytes the mod adds to the end of .rsrc): setmode +0x0 (entry of FUN_004117a0),
/// present +0x2a8 (the offscreen -> back buffer copy at 0x40d6e1, and the two copies
/// of the loading screen at 0x45b695 and 0x459701), mouse +0x55c
/// (OnMouseMove, 0x415a90), typing +0x5d6 / pretype +0x60b / gamekey +0x61a (no
/// shortcuts while typing). Data: the key a text field took at 0x71d7f0, DDBLTFX at
/// 0x71d800, our surface at 0x71d900, the window position and fill rect at
/// 0x71d920-0x71d940, the borderless flag at 0x71d944 (window size at 0x71d948),
/// DDSURFACEDESC at 0x71d980.
pub const MENU_VA: u32 = 0x71d000;
pub const MENU_HEX: &str = include_str!("../asm/menu.hex");

pub struct MenuHook {
    pub va: u32,
    pub to: u32,
    pub op: u8,
    pub orig: &'static str,
    pub what: &'static str,
}

pub const MENU_HOOKS: [MenuHook; 11] = [
    MenuHook { va: 0x4117a0, to: 0x0, op: 0xe9, orig: "a1b0276e00", what: "menú principal: el modo 800x600 pasa a la resolución elegida (FUN_004117a0)" },
    MenuHook { va: 0x40d6e1, to: 0x2a8, op: 0xe8, orig: "e85a230000", what: "menú principal: la imagen de 800x600 se amplía y centra en pantalla (0x40d6e1)" },
    MenuHook { va: 0x415a90, to: 0x55c, op: 0xe9, orig: "a1d0276e00", what: "menú principal: el ratón se traduce al menú ampliado (OnMouseMove)" },
    // The "please wait" picture shown while a game loads or starts (mplayer.ini ANIM52,
    // images/background/ladescreen.jpg) is drawn and shown at once, outside the frame
    // loop, with its own offscreen -> back buffer copy: FUN_0045b600 and FUN_00459100.
    MenuHook { va: 0x45b695, to: 0x2a8, op: 0xe8, orig: "e8a643fbff", what: "pantalla de carga: se amplía y centra igual que el menú (0x45b695)" },
    MenuHook { va: 0x459701, to: 0x2a8, op: 0xe8, orig: "e83a63fbff", what: "pantalla de espera: se amplía y centra igual que el menú (0x459701)" },
    // Typing in a text field doesn't fire shortcuts: typing / pretype / gamekey.
    MenuHook { va: 0x415cb0, to: 0x5d6, op: 0xe9, orig: "81ec040100", what: "al escribir en un campo de texto, el espacio, la letra o el número no cuenta como atajo (FUN_00415cb0)" },
    MenuHook { va: 0x44b395, to: 0x60b, op: 0xe8, orig: "e886fefbff", what: "pantalla de juego: se anota si un campo de texto se queda la tecla (0x44b395)" },
    MenuHook { va: 0x44b39a, to: 0x61a, op: 0xe9, orig: "83fe1b7526", what: "pantalla de juego: no trata como atajo la tecla escrita en un campo de texto (0x44b39a)" },
    // Frames per second from the Options (DEPTH_PATCHES): fpswait / dnext / dprev.
    MenuHook { va: 0x411c85, to: 0x643, op: 0xe9, orig: "8bce2bc883", what: "fotogramas por segundo: la espera entre fotogramas sigue lo elegido en Opciones (FUN_00411c60)" },
    MenuHook { va: 0x429920, to: 0x67f, op: 0xe9, orig: "8b41085356", what: "Opciones: + de fotogramas por segundo (FUN_00429920)" },
    MenuHook { va: 0x429960, to: 0x69a, op: 0xe9, orig: "8b41085356", what: "Opciones: - de fotogramas por segundo (FUN_00429960)" },
];
pub const RSRC_GROW: u32 = 0x1000;
pub const FILE_SIZE_113: usize = 0x2d4000;
pub const RESIZE_HOOK_VA: u32 = 0x4506c6; // start of the large-layout branch (mov eax,[esi+0xa90])
pub const RESIZE_HOOK_ORIG: &str = "8b86900a0000";

// ---------------------------------------------------------------- small helpers

pub fn hex(s: &str) -> Vec<u8> {
    let s = s.trim();
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap_or(0))
        .collect()
}

fn u32_at(d: &[u8], o: usize) -> u32 {
    if o + 4 > d.len() {
        return 0;
    }
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

fn i32_at(d: &[u8], o: usize) -> i32 {
    u32_at(d, o) as i32
}

fn u16_at(d: &[u8], o: usize) -> u16 {
    if o + 2 > d.len() {
        return 0;
    }
    u16::from_le_bytes([d[o], d[o + 1]])
}

fn set_u32(d: &mut [u8], o: usize, v: u32) {
    d[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

fn set_i32(d: &mut [u8], o: usize, v: i32) {
    set_u32(d, o, v as u32);
}

/// Bytes as text the way the game's own files are compared: one char per byte, up to
/// the first zero.
fn ascii(b: &[u8]) -> String {
    b.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

/// Strips whitespace and control characters at both ends.
fn strip(s: &str) -> &str {
    s.trim_matches(|c: char| (c as u32) <= 32)
}

/// Leading integer of a string (0 when there is none).
fn to_int(s: &str) -> i64 {
    let s = strip(s);
    let mut end = 0;
    for (i, c) in s.char_indices() {
        if c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+')) {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    s[..end].parse().unwrap_or(0)
}

pub fn validate(entries: &[Res]) -> String {
    if entries.len() < 2 {
        return "Elige al menos una resolución además de 800 x 600.".into();
    }
    if entries.len() > MAX_ENTRIES {
        return format!("Caben como mucho {} resoluciones en el menú.", MAX_ENTRIES);
    }
    if entries[0] != r(800, 600) {
        return "La primera resolución debe ser 800 x 600.".into();
    }
    for e in &entries[1..] {
        if e.w < MIN_W || e.h < MIN_H {
            return format!("La resolución mínima es {}x{}.", MIN_W, MIN_H);
        }
        if e.w > MAX_W || e.h > MAX_H {
            return format!("La resolución máxima es {}x{}.", MAX_W, MAX_H);
        }
    }
    String::new()
}

pub fn menu_label(w: u32, h: u32) -> String {
    let s = format!("{} x {}", w, h);
    if s.chars().count() > LABEL_ROOM - 1 {
        return format!("{}x{}", w, h);
    }
    s
}

pub fn menu_labels(entries: &[Res]) -> Vec<String> {
    entries.iter().map(|e| menu_label(e.w, e.h)).collect()
}

/// Sorted, without duplicates, 800 x 600 first.
pub fn normalize(entries: &[Res]) -> Vec<Res> {
    let mut rest: Vec<Res> = Vec::new();
    for e in entries {
        if *e == r(800, 600) || rest.contains(e) {
            continue;
        }
        rest.push(*e);
    }
    rest.sort();
    let mut out = vec![r(800, 600)];
    out.extend(rest);
    out
}

pub fn largest(entries: &[Res]) -> (u32, u32) {
    let mut m = (1280, 1024);
    for e in entries.iter().skip(1) {
        m.0 = m.0.max(e.w);
        m.1 = m.1.max(e.h);
    }
    m
}

pub fn sha256(data: &[u8]) -> String {
    let d = Sha256::digest(data);
    d.iter().map(|b| format!("{:02x}", b)).collect()
}

// Section layout of the 1.13 FX program (checked against its section headers in the
// test `section_layout_matches_the_program`).
pub const IMAGE_BASE: u32 = 0x400000;
pub const TEXT_VA: u32 = 0x401000;
pub const DATA_VA: u32 = 0x693000;
pub const DATA_RAW_SIZE: u32 = 0x3a000;
/// End of the part of .data stored in the file. From here to RSRC_VA .data is memory
/// only (zero-filled at load), with no bytes in the file.
pub const DATA_FILE_END_VA: u32 = DATA_VA + DATA_RAW_SIZE;
pub const RSRC_RAW_SIZE: u32 = 0x7000;

/// VA -> position in the file, or None where the address has no bytes in the file.
pub fn foff(va: u32) -> Option<usize> {
    // .text, .rdata and the stored part of .data: the file mirrors memory
    // (raw = VA - 0x400000)
    if (TEXT_VA..DATA_FILE_END_VA).contains(&va) {
        return Some((va - IMAGE_BASE) as usize);
    }
    // .rsrc, including the RSRC_GROW bytes the mod appends to it
    if (RSRC_VA..RSRC_VA + RSRC_RAW_SIZE + RSRC_GROW).contains(&va) {
        return Some((va - RSRC_VA + RSRC_RAW) as usize);
    }
    None
}

fn bytes_at(d: &[u8], va: u32, n: usize) -> &[u8] {
    match foff(va) {
        Some(o) if o < d.len() => &d[o..(o + n).min(d.len())],
        _ => &[],
    }
}

fn put(d: &mut [u8], va: u32, b: &[u8]) {
    let o = foff(va).expect("address outside the program");
    d[o..o + b.len()].copy_from_slice(b);
}

fn jmp(from_va: u32, to_va: u32) -> Vec<u8> {
    let mut b = vec![0xe9];
    b.extend_from_slice(&((to_va as i64 - (from_va as i64 + 5)) as i32).to_le_bytes());
    b
}

fn section_header(d: &[u8], name: &str) -> Option<usize> {
    let pe = u32_at(d, 0x3c) as usize;
    let count = u16_at(d, pe + 6) as usize;
    let opt = u16_at(d, pe + 20) as usize;
    for i in 0..count {
        let sh = pe + 24 + opt + i * 40;
        if sh + name.len() <= d.len() && ascii(&d[sh..sh + name.len()]) == name {
            return Some(sh);
        }
    }
    None
}

// ---------------------------------------------------------------- the program

pub struct Patched {
    pub data: Vec<u8>,
    pub changes: Vec<String>,
}

/// Patches a copy of the program.
pub fn patch_exe(src: &[u8], entries: &[Res], extras: Extras) -> Result<Patched, String> {
    let bad = validate(entries);
    if !bad.is_empty() {
        return Err(bad);
    }
    let bad = validate_keys(&extras.keys);
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut d = src.to_vec();
    if d.len() != FILE_SIZE_113 {
        return Err(format!("Este archivo no tiene el tamaño de Patrician3.exe 1.13 ({} bytes).", d.len()));
    }
    // every place must still hold the original code
    let mut checks: Vec<(u32, &str, String)> = Vec::new();
    for h in &HOOKS {
        checks.push((h.va, h.orig, h.what.to_string()));
    }
    for s in &SITES {
        checks.push((s.va, s.orig, format!("resolución de la casilla (0x{:x})", s.va)));
    }
    for p in SMALL_PATCHES.iter().chain(&M_KEY_PATCHES).chain(&SKIP_INTRO_PATCHES).chain(&WINDOWED_PATCHES) {
        checks.push((p.va, p.orig, p.what.to_string()));
    }
    for s in &KEY_SITES {
        checks.push((s.va, s.orig, format!("atajo {} (0x{:x})", SHORTCUTS[s.shortcut].0, s.va)));
    }
    checks.push((RESIZE_HOOK_VA, RESIZE_HOOK_ORIG, "rama del diseño grande".to_string()));
    for p in &DEPTH_PATCHES {
        checks.push((p.va, p.orig, p.what.to_string()));
    }
    for h in &MENU_HOOKS {
        checks.push((h.va, h.orig, h.what.to_string()));
    }
    for (va, orig, what) in &checks {
        let want = hex(orig);
        if bytes_at(&d, *va, want.len()) != want.as_slice() {
            return Err(format!(
                "No reconozco este Patrician3.exe (en 0x{:x}: {}). ¿Es la versión 1.13 de FX sin modificar?",
                va, what
            ));
        }
    }
    if bytes_at(&d, 0x71c840, 0x7c0).iter().any(|&b| b != 0) {
        return Err("El hueco libre al final de .rsrc no está vacío (¿ya tiene otro mod?).".into());
    }
    let sh = section_header(&d, ".rsrc").ok_or_else(|| "No encuentro la sección .rsrc.".to_string())?;
    let mut changes: Vec<String> = Vec::new();

    // 0) .rsrc grows by 0x1000 bytes (zeros) for the main-menu code
    d.resize(d.len() + RSRC_GROW as usize, 0);
    // 1) new code
    put(&mut d, CAVE_VA, &hex(CAVE_HEX));
    put(&mut d, MENU_VA, &hex(MENU_HEX));
    let mut fx = vec![0u8; 100];
    set_u32(&mut fx, 0, 100); // DDBLTFX.dwSize; fill colour 0 = black
    put(&mut d, 0x71d800, &fx);
    let mut desc = vec![0u8; 108];
    set_u32(&mut desc, 0, 108); // DDSURFACEDESC.dwSize
    set_u32(&mut desc, 4, 7); // DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH
    set_u32(&mut desc, 8, 600);
    set_u32(&mut desc, 12, 800);
    set_u32(&mut desc, 104, 0x40); // DDSCAPS_OFFSCREENPLAIN
    put(&mut d, 0x71d980, &desc);
    for h in &MENU_HOOKS {
        let mut j = jmp(h.va, MENU_VA + h.to);
        j[0] = h.op;
        put(&mut d, h.va, &j);
        changes.push(h.what.to_string());
    }
    changes.push("código nuevo del menú, del marco y del mapa (772 bytes en 0x71c880)".into());
    // 2) hooks
    for h in &HOOKS {
        put(&mut d, h.va, &jmp(h.va, CAVE_VA + h.to));
        changes.push(h.what.to_string());
    }
    let mut hook = jmp(RESIZE_HOOK_VA, CAVE_VA + 0xd3);
    hook.push(0x90);
    put(&mut d, RESIZE_HOOK_VA, &hook);
    changes.push("recolocar barra y panel al tamaño real (0x4506c6)".into());
    // 3) table lookups and layout
    for s in &SITES {
        put(&mut d, s.va, &hex(s.hex));
    }
    changes.push("los 5 sitios que aplican la resolución leen la tabla nueva".into());
    for p in SMALL_PATCHES.iter().chain(&M_KEY_PATCHES) {
        put(&mut d, p.va, &hex(p.new));
        changes.push(p.what.to_string());
    }
    if extras.skip_intro {
        for p in &SKIP_INTRO_PATCHES {
            put(&mut d, p.va, &hex(p.new));
            changes.push(p.what.to_string());
        }
    } else {
        changes.push("vídeos de inicio: se dejan como en el original (elegido así)".into());
    }
    if extras.windowed {
        put(&mut d, BORDERLESS_VA, &1u32.to_le_bytes());
        changes.push("modo ventana sin bordes: sin título ni borde, centrada".into());
    }
    if extras.windowed {
        for p in &WINDOWED_PATCHES {
            put(&mut d, p.va, &hex(p.new));
            changes.push(p.what.to_string());
        }
    }
    // frame rate in the game's Options
    for p in &DEPTH_PATCHES {
        put(&mut d, p.va, &hex(p.new));
        changes.push(p.what.to_string());
    }
    let ms: Vec<u8> = FPS_CHOICES.iter().map(|c| c.0).collect();
    put(&mut d, FPSMS_VA, &ms);
    put(&mut d, FPSSTR_VA, &fps_table());
    for i in 0..FPS_CHOICES.len() as u32 {
        put(&mut d, FPSPTR_VA + i * 4, &(FPSSTR_VA + i * LABEL_ROOM as u32).to_le_bytes());
    }
    put_keys(&mut d, &extras.keys);
    for (i, (name, vk, _)) in SHORTCUTS.iter().enumerate() {
        if extras.keys[i] != *vk {
            changes.push(format!("atajo {}: ahora con {}", name, key_name(extras.keys[i])));
        }
    }
    // 4) data
    put(&mut d, N_VA, &(entries.len() as u32).to_le_bytes());
    for (i, e) in entries.iter().enumerate() {
        let i = i as u32;
        let mut wh = e.w.to_le_bytes().to_vec();
        wh.extend_from_slice(&e.h.to_le_bytes());
        put(&mut d, TBL_VA + i * 8, &wh);
        let mut lb = menu_label(e.w, e.h).into_bytes();
        lb.resize(LABEL_ROOM, 0);
        put(&mut d, LBLSTR_VA + i * LABEL_ROOM as u32, &lb);
        put(&mut d, LBLPTR_VA + i * 4, &(LBLSTR_VA + i * LABEL_ROOM as u32).to_le_bytes());
    }
    changes.push(format!(
        "menú con {} resoluciones: {}",
        entries.len(),
        menu_labels(entries).join(", ")
    ));
    // 5) .rsrc: whole tail loaded, readable + executable
    set_u32(&mut d, sh + 8, 0x7000 + RSRC_GROW); // VirtualSize
    set_u32(&mut d, sh + 16, 0x7000 + RSRC_GROW); // SizeOfRawData
    let ch = u32_at(&d, sh + 36) | 0xA0000020;
    set_u32(&mut d, sh + 36, ch);
    let pe = u32_at(&d, 0x3c) as usize;
    set_u32(&mut d, pe + 24 + 56, 0x31d000 + RSRC_GROW); // SizeOfImage
    Ok(Patched { data: d, changes })
}

pub struct Verified {
    pub ok: bool,
    pub count: u32,
    pub labels: Vec<String>,
    pub hooks: usize,
    pub menu: bool,
    pub extras: Extras,
}

/// Reads a patched program back on its own terms.
pub fn verify_exe(d: &[u8], entries: &[Res], extras: Extras) -> Verified {
    let mut out = Verified { ok: false, count: 0, labels: vec![], hooks: 0, menu: false, extras: installed_extras(d) };
    if d.len() < (RSRC_RAW + 0x8000) as usize {
        return out;
    }
    out.count = u32_at(bytes_at(d, N_VA, 4), 0);
    let mut sizes_ok = true;
    for i in 0..(out.count as usize).min(MAX_ENTRIES + 1) {
        let wh = bytes_at(d, TBL_VA + i as u32 * 8, 8);
        out.labels.push(ascii(bytes_at(d, LBLSTR_VA + (i * LABEL_ROOM) as u32, LABEL_ROOM)));
        if i < entries.len() && (u32_at(wh, 0) != entries[i].w || u32_at(wh, 4) != entries[i].h) {
            sizes_ok = false;
        }
    }
    out.hooks = HOOKS
        .iter()
        .filter(|h| bytes_at(d, h.va, 5) == jmp(h.va, CAVE_VA + h.to).as_slice())
        .count();
    let menu_hex = hex(MENU_HEX);
    let mut menu_ok = bytes_at(d, MENU_VA, menu_hex.len()) == menu_hex.as_slice();
    for h in &MENU_HOOKS {
        let mut j = jmp(h.va, MENU_VA + h.to);
        j[0] = h.op;
        if bytes_at(d, h.va, 5) != j.as_slice() {
            menu_ok = false;
        }
    }
    out.menu = menu_ok;
    let cave_hex = cave_bytes(&extras.keys);
    let cave_ok = bytes_at(d, CAVE_VA, cave_hex.len()) == cave_hex.as_slice();
    // every shortcut reads the chosen key, and the M key reaches the cave
    let keys_ok = KEY_SITES.iter().all(|s| bytes_at(d, s.va, s.orig.len() / 2) == key_instruction(s, &extras.keys))
        && M_KEY_PATCHES.iter().all(|p| bytes_at(d, p.va, p.new.len() / 2) == hex(p.new).as_slice());
    // a feature left out keeps the game's own bytes
    let extras_ok = (if extras.skip_intro { out.extras.skip_intro } else { clean_of(d, &SKIP_INTRO_PATCHES) })
        && (if extras.windowed { out.extras.windowed } else { clean_of(d, &WINDOWED_PATCHES) })
        && out.extras.borderless == extras.windowed
;
    let fps_ok = DEPTH_PATCHES.iter().all(|p| bytes_at(d, p.va, p.new.len() / 2) == hex(p.new).as_slice())
        && bytes_at(d, FPSSTR_VA, FPS_CHOICES.len() * LABEL_ROOM) == fps_table().as_slice();
    out.ok = cave_ok
        && menu_ok
        && keys_ok
        && fps_ok
        && extras_ok
        && sizes_ok
        && out.hooks == HOOKS.len()
        && out.count as usize == entries.len()
        && out.labels == menu_labels(entries);
    out
}

// ---------------------------------------------------------------- INI files

/// The sea chart (FUN_00471780) copies its 2400 x 1800 background 1:1 into a view of
/// (width − 284) x (height − 42); a bigger view used to repeat the map. The texture
/// gets a black margin up to the biggest view in the list.
pub const CHART_W: u32 = 2400;
pub const CHART_H: u32 = 1800;
pub const CHART_TOP: u32 = 42;

pub fn chart_size(entries: &[Res]) -> (u32, u32) {
    let m = largest(entries);
    (CHART_W.max(m.0 - SIDE_PANEL_W), CHART_H.max(m.1 - CHART_TOP))
}

pub struct BmpInfo {
    pub pix: usize,
    pub w: i32,
    pub h: i32,
    pub bpp: u16,
    pub comp: u32,
}

pub fn bmp_info(d: &[u8]) -> Option<BmpInfo> {
    if d.len() < 54 || d[0] != 0x42 || d[1] != 0x4d {
        return None;
    }
    Some(BmpInfo { pix: u32_at(d, 10) as usize, w: i32_at(d, 18), h: i32_at(d, 22), bpp: u16_at(d, 28), comp: u32_at(d, 30) })
}

/// The palette entry with the darkest colour.
fn darkest(d: &[u8], pix: usize) -> u8 {
    let mut black = 0usize;
    let mut best = 1u32 << 30;
    for i in 0..pix.saturating_sub(54) / 4 {
        let sum = d[54 + i * 4] as u32 + d[55 + i * 4] as u32 + d[56 + i * 4] as u32;
        if sum < best {
            best = sum;
            black = i;
        }
    }
    black as u8
}

fn finish_bmp(d: &[u8], pix: usize, body: Vec<u8>, nw: u32, nh_signed: i32) -> Vec<u8> {
    let mut header = d[..pix].to_vec();
    let total = (header.len() + body.len()) as u32;
    set_u32(&mut header, 2, total);
    set_i32(&mut header, 18, nw as i32);
    set_i32(&mut header, 22, nh_signed);
    set_u32(&mut header, 34, body.len() as u32);
    header.extend_from_slice(&body);
    header
}

fn bmp8(d: &[u8]) -> Option<BmpInfo> {
    let bi = bmp_info(d)?;
    if bi.bpp != 8 || bi.comp != 0 || bi.pix > d.len() {
        return None;
    }
    Some(bi)
}

/// The chart image with the margin: the original pixels at the top-left, the palette's
/// darkest colour everywhere else.
pub fn chart_pad(d: &[u8], nw: u32, nh: u32) -> Vec<u8> {
    let Some(bi) = bmp8(d) else { return vec![] };
    let w = bi.w as usize;
    let h = bi.h.unsigned_abs() as usize;
    let (nw_, nh_) = (nw as usize, nh as usize);
    let stride = (w + 3) & !3;
    let nstride = (nw_ + 3) & !3;
    let black = darkest(d, bi.pix);
    let top_down = bi.h < 0;
    let mut body = vec![black; nstride * nh_];
    for row in 0..h.min(nh_) {
        let srow = bi.pix + (if top_down { row } else { h - 1 - row }) * stride;
        let drow = (if top_down { row } else { nh_ - 1 - row }) * nstride;
        let n = w.min(nw_);
        body[drow..drow + n].copy_from_slice(&d[srow..srow + n]);
    }
    finish_bmp(d, bi.pix, body, nw, if top_down { -(nh as i32) } else { nh as i32 })
}

/// INI rules: [(section, [(key, value)])] in the order they are applied.
pub type Rules = Vec<(String, Vec<(String, String)>)>;

/// The large layout's files are sized for the largest resolution; the new code
/// trims the bar and panel to the real size while the game runs.
pub fn ini_rules(entries: &[Res]) -> Vec<(&'static str, Rules)> {
    let m = largest(entries);
    let bw = m.0 - SIDE_PANEL_W;
    let ph = m.1 - TOP_ROWS;
    let cs = chart_size(entries);
    let sec = |name: &str, kv: &[(&str, String)]| {
        (name.to_string(), kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<Vec<_>>())
    };
    vec![
        // [SCREEN2]/[ANIM2]/[TEX30024] keep the game's own 1280 x 1024 values: the new
        // code gives every resolution its own map section (see map_* below).
        ("accelMap.ini", vec![
            sec("SCREEN2", &[("Size", "1280 1024".into())]),
            sec("ANIM2", &[("Frame0", "30024 0 0 0 0 1280 1024 0".into())]),
        ]),
        ("textures.ini", vec![
            sec("TEX9", &[("TextureFile", "images/HauptscreenE1280.bmp".into()), ("OffsetNSize0", format!("0 0 {} {}", SIDE_PANEL_W, ph))]),
            sec("TEX11", &[("TextureFile", "images/HauptscreenA1280.bmp".into()), ("OffsetNSize0", format!("0 0 {} {}", bw, BAR_H))]),
            sec("TEX30024", &[("TextureFile", "images/Vollansichtskarte1280.bmp".into()), ("OffsetNSize0", "0 0 1280 1024".into())]),
            // sea chart background: the 2400 x 1800 map with a black margin to the right
            // and below, as big as the widest/tallest chart view in the list
            sec("TEX16036", &[("TextureFile", "images/Vollansichtskarte.bmp".into()), ("OffsetNSize0", format!("0 0 {} {}", cs.0, cs.1))]),
        ]),
        ("screenGame.ini", vec![
            sec("ANIM42", &[("Frame0", format!("11 0 0 0 0 {} {} 0", bw, BAR_H))]),
            sec("ANIM44", &[("Frame0", format!("9 0 0 0 0 {} {} 0", SIDE_PANEL_W, ph)), ("Pos", format!("{} {}", bw, TOP_ROWS))]),
        ]),
    ]
}

// ---------------------------------------------------------------- full-screen map
// The full-screen sea chart is accelMap.ini's screen: its Size sets where the towns
// are drawn and clicked, and its ANIM frame draws the texture 1:1 (cropped, never
// scaled). So each resolution gets a section of its own, [SCREEN3+i]/[ANIM3+i], with
// a texture [TEX30100+i] of exactly that size; the new code (mapsec, hooked at
// 0x450757) loads the section that matches the current width/height.
pub const MAP_SECTION_BASE: usize = 3;
pub const MAP_TEX_BASE: usize = 30100;

pub fn map_image_name(w: u32, h: u32) -> String {
    format!("Vollansichtskarte_{}x{}.bmp", w, h)
}

pub fn map_accel_block(entries: &[Res]) -> String {
    let mut t = String::new();
    for (i, e) in entries.iter().enumerate().skip(1) {
        let k = MAP_SECTION_BASE + i;
        t += &format!("\r\n[SCREEN{k}]\r\nCount=0\r\nSize={} {}\r\nType=normal\r\nAnimBGID={k}\r\nFontID=2\r\n", e.w, e.h);
        t += &format!(
            "\r\n[ANIM{k}]\r\nCount=1\r\nFrameCount0=1\r\nFrame0={} 0 0 0 0 {} {} 0\r\nTimerCount=1\r\nTimers=./scripts/accelMap.ini\r\nTimerIDs=0\r\n",
            MAP_TEX_BASE + i, e.w, e.h
        );
    }
    t
}

pub fn map_texture_block(entries: &[Res]) -> String {
    let mut t = String::new();
    for (i, e) in entries.iter().enumerate().skip(1) {
        t += &format!(
            "\r\n[TEX{}]\r\nTextureFile=images/{}\r\nUseAlpha=false\r\nCount=1\r\nOffsetNSize0=0 0 {} {}\r\n",
            MAP_TEX_BASE + i, map_image_name(e.w, e.h), e.w, e.h
        );
    }
    t
}

/// Appends text after the file's last line, keeping CRLF.
pub fn append_ini(src: &[u8], block: &str) -> Vec<u8> {
    let mut n = src.len();
    while n > 0 && (src[n - 1] == 10 || src[n - 1] == 13) {
        n -= 1;
    }
    let mut out = src[..n].to_vec();
    out.extend_from_slice(format!("\r\n{}", block).as_bytes());
    out
}

/// Splits raw bytes into lines: (body without CR, had CR, had LF).
fn lines(src: &[u8]) -> Vec<(&[u8], bool, bool)> {
    let mut v = Vec::new();
    let n = src.len();
    let mut start = 0;
    while start < n {
        let mut end = start;
        while end < n && src[end] != 10 {
            end += 1;
        }
        let line = &src[start..end];
        let has_cr = !line.is_empty() && line[line.len() - 1] == 13;
        let body = if has_cr { &line[..line.len() - 1] } else { line };
        v.push((body, has_cr, end < n));
        start = end + 1;
    }
    v
}

fn section_of(t: &str) -> Option<String> {
    if t.len() >= 2 && t.starts_with('[') && t.ends_with(']') {
        Some(t[1..t.len() - 1].to_string())
    } else {
        None
    }
}

/// scrollmaps.ini [TEXLIST30000] lists the textures the sea chart loads: the map
/// textures are added to it (Count and IDs). None when either line is missing.
pub fn edit_scrollmaps(src: &[u8], entries: &[Res]) -> Option<Vec<u8>> {
    let mut section = String::new();
    let (mut count_done, mut ids_done) = (false, false);
    let extra: Vec<String> = (1..entries.len()).map(|i| (MAP_TEX_BASE + i).to_string()).collect();
    let mut out = Vec::new();
    for (body, has_cr, has_lf) in lines(src) {
        let raw = ascii(body);
        let t = strip(&raw);
        let mut new_body: Vec<u8> = body.to_vec();
        if let Some(s) = section_of(t) {
            section = s;
        } else if section == "TEXLIST30000" && t.starts_with("Count=") {
            new_body = format!("Count={}", to_int(&t[6..]) + extra.len() as i64).into_bytes();
            count_done = true;
        } else if section == "TEXLIST30000" && t.starts_with("IDs=") {
            let mut ids: Vec<String> = t[4..].split(' ').filter(|x| !x.is_empty()).map(String::from).collect();
            for x in &extra {
                if !ids.contains(x) {
                    ids.push(x.clone());
                }
            }
            new_body = format!("IDs={}", ids.join(" ")).into_bytes();
            ids_done = true;
        }
        out.extend_from_slice(&new_body);
        if has_cr {
            out.push(13);
        }
        if has_lf {
            out.push(10);
        }
    }
    if count_done && ids_done {
        Some(out)
    } else {
        None
    }
}

pub struct IniEdit {
    pub data: Vec<u8>,
    pub changed: usize,
    pub missing: Vec<String>,
}

/// Works on raw bytes so the files' own Latin-1 characters and line ends stay.
pub fn edit_ini(src: &[u8], rules: &Rules) -> IniEdit {
    let mut out = Vec::new();
    let mut section = String::new();
    let mut done: Vec<String> = Vec::new();
    let mut changed = 0;
    for (body, has_cr, has_lf) in lines(src) {
        let raw = ascii(body);
        let text = strip(&raw);
        let mut replaced = false;
        if let Some(s) = section_of(text) {
            section = s;
        } else if let Some(eq) = text.find('=').filter(|&p| p > 0) {
            if let Some((_, sec)) = rules.iter().find(|(s, _)| *s == section) {
                let key = strip(&text[..eq]);
                if let Some((_, v)) = sec.iter().find(|(k, _)| k == key) {
                    out.extend_from_slice(format!("{}={}", key, v).as_bytes());
                    replaced = true;
                    changed += 1;
                    done.push(format!("{}/{}", section, key));
                }
            }
        }
        if !replaced {
            out.extend_from_slice(body);
        }
        if has_cr {
            out.push(13);
        }
        if has_lf {
            out.push(10);
        }
    }
    let mut missing = Vec::new();
    for (s, kv) in rules {
        for (k, _) in kv {
            if !done.contains(&format!("{}/{}", s, k)) {
                missing.push(format!("[{}] {}", s, k));
            }
        }
    }
    IniEdit { data: out, changed, missing }
}

pub fn ini_value(text: &str, section: &str, key: &str) -> String {
    let mut cur = String::new();
    let prefix = format!("{}=", key);
    for raw in text.split('\n') {
        let line = strip(raw);
        if let Some(s) = section_of(line) {
            cur = s;
        } else if cur == section && line.starts_with(&prefix) {
            return line[prefix.len()..].to_string();
        }
    }
    String::new()
}

// ---------------------------------------------------------------- 8-bit BMP

/// The full-screen map for one resolution: a W x H canvas in the palette's darkest
/// colour with the 2400 x 1800 map scaled uniformly (s = min(W/2400, H/1800)) and
/// centred, the same placement scaleset (0x71ca24) gives the towns.
pub fn map_canvas(d: &[u8], nw: u32, nh: u32) -> Vec<u8> {
    let Some(bi) = bmp8(d) else { return vec![] };
    let w = bi.w as i64;
    let h = bi.h.unsigned_abs() as i64;
    let (nwi, nhi) = (nw as i64, nh as i64);
    let stride = ((w + 3) & !3) as usize;
    let nstride = ((nwi + 3) & !3) as usize;
    let black = darkest(d, bi.pix);
    let s = (nw as f64 / 2400.0).min(nh as f64 / 1800.0);
    let mut mw = (2400.0 * s + 0.5) as i64;
    let mut mh = (1800.0 * s + 0.5) as i64;
    let ox = ((nw as f64 - 2400.0 * s) / 2.0 + 0.5) as i64;
    let oy = ((nh as f64 - 1800.0 * s) / 2.0 + 0.5) as i64;
    mw = mw.min(nwi - ox);
    mh = mh.min(nhi - oy);
    let mut body = vec![black; nstride * nhi as usize];
    let xmap: Vec<usize> = (0..mw).map(|c| (w - 1).min(c * w / mw) as usize).collect();
    let top_down = bi.h < 0;
    for row in 0..mh {
        let sy = (h - 1).min(row * h / mh); // source row counted from the top
        let srow = bi.pix + (if top_down { sy } else { h - 1 - sy }) as usize * stride;
        let dy = oy + row;
        let drow = (if top_down { dy } else { nhi - 1 - dy }) as usize * nstride + ox as usize;
        for (c, &x) in xmap.iter().enumerate() {
            body[drow + c] = d[srow + x];
        }
    }
    finish_bmp(d, bi.pix, body, nw, if top_down { -(nh as i32) } else { nh as i32 })
}

/// Resizes an uncompressed 8-bit (palette) BMP, keeping its palette exactly.
/// Stretch: nearest neighbour. Bar: keep `cap` columns at each end, repeat the middle.
pub fn resize_bmp8(d: &[u8], nw: u32, nh: u32, bar: bool, cap: u32) -> Vec<u8> {
    let Some(bi) = bmp8(d) else { return vec![] };
    let w = bi.w as i64;
    let h = bi.h.unsigned_abs() as i64;
    let (nwi, nhi, cap) = (nw as i64, nh as i64, cap as i64);
    let stride = ((w + 3) & !3) as usize;
    let nstride = ((nwi + 3) & !3) as usize;
    let xmap: Vec<usize> = (0..nwi)
        .map(|x| {
            (if bar && w > cap * 2 {
                if x < cap {
                    x
                } else if x >= nwi - cap {
                    w - (nwi - x)
                } else {
                    cap + (x - cap) % (w - cap * 2)
                }
            } else {
                (w - 1).min(x * w / nwi)
            }) as usize
        })
        .collect();
    let mut body = vec![0u8; nstride * nhi as usize];
    for y in 0..nhi {
        let srow = bi.pix + (h - 1).min(y * h / nhi) as usize * stride;
        let drow = y as usize * nstride;
        for (x, &sx) in xmap.iter().enumerate() {
            body[drow + x] = d[srow + sx];
        }
    }
    finish_bmp(d, bi.pix, body, nw, if bi.h > 0 { nh as i32 } else { -(nh as i32) })
}

#[derive(Clone, Copy, PartialEq)]
pub enum ImgMode {
    Bar,
    Stretch,
    Copy,
    Pad,
    Canvas,
}

pub struct ImageRule {
    pub src: &'static str,
    pub file: String,
    pub w: u32,
    pub h: u32,
    pub mode: ImgMode,
}

pub fn image_rules(entries: &[Res]) -> Vec<ImageRule> {
    let m = largest(entries);
    let cs = chart_size(entries);
    let mut out = vec![
        // top bar
        ImageRule { src: "HauptscreenA1280.bmp", file: "HauptscreenA1280.bmp".into(), w: m.0 - SIDE_PANEL_W, h: BAR_H, mode: ImgMode::Bar },
        // lower-right panel
        ImageRule { src: "HauptscreenE1280.bmp", file: "HauptscreenE1280.bmp".into(), w: SIDE_PANEL_W, h: m.1 - TOP_ROWS, mode: ImgMode::Stretch },
        // the game's own map, back at its original size (an older version of the mod enlarged it)
        ImageRule { src: "Vollansichtskarte1280.bmp", file: "Vollansichtskarte1280.bmp".into(), w: 0, h: 0, mode: ImgMode::Copy },
        // sea chart with a black margin
        ImageRule { src: "Vollansichtskarte.bmp", file: "Vollansichtskarte.bmp".into(), w: cs.0, h: cs.1, mode: ImgMode::Pad },
    ];
    // one full-screen map per resolution: the original map, uniformly scaled and centred on black
    for e in entries.iter().skip(1) {
        out.push(ImageRule { src: "Vollansichtskarte.bmp", file: map_image_name(e.w, e.h), w: e.w, h: e.h, mode: ImgMode::Canvas });
    }
    out
}

// ---------------------------------------------------------------- registry

/// FUN_004299c0 reads HKLM\SOFTWARE\Ascaron\Patrizier 2 (UNTESTED / OK / INAVAILABLE).
/// The new menu code no longer depends on it for resolutions, but the colour depth
/// rows still do, so the file marks every mode OK (plain and WOW6432Node keys).
pub const REG_KEYS: [&str; 2] = [
    "HKEY_LOCAL_MACHINE\\SOFTWARE\\Ascaron\\Patrizier 2",
    "HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\Ascaron\\Patrizier 2",
];
pub const REG_MODES: [&str; 6] = ["800x600x16", "1024x768x16", "1280x1024x16", "800x600x32", "1024x768x32", "1280x1024x32"];

pub fn registry_file() -> Vec<u8> {
    let mut lines: Vec<String> = vec!["Windows Registry Editor Version 5.00".into(), String::new()];
    for k in REG_KEYS {
        lines.push(format!("[{}]", k));
        for m in REG_MODES {
            lines.push(format!("\"{}\"=\"OK\"", m));
        }
        lines.push(String::new());
    }
    lines.join("\r\n").into_bytes()
}

// ---------------------------------------------------------------- undoing an earlier copy

/// Every byte any version of this mod's program changes, with its original value
/// (file offset, original bytes), plus the zero tail of .rsrc. Used to rebuild the
/// untouched 1.13 program from one that already has the mod but no backup (copied by
/// hand); the result must match SHA_113_FX exactly or it is not used.
pub const UNPATCH_REGIONS: [(usize, &str); 57] = [
    (0x15cb0, "81ec040100"),
    (0x4b395, "e886fefbff"),
    (0x4b39a, "83fe1b7526"),
    (0x298, "40680000"),
    (0x2a0, "00700000"),
    (0x170, "00d03100"),
    (0xd6e1, "e85a230000"),
    (0x5b695, "e8a643fbff"),
    (0x59701, "e83a63fbff"),
    (0x117a0, "a1b0276e00"),
    (0x15a90, "a1d0276e00"),
    (0x2b4, "40000040"),
    (0x28210, "83ec08db41"),
    (0x2838b, "74"),
    (0x284e6, "dd5c2434dd442434"),
    (0x28500, "dd5c2438dd442438"),
    (0x28a43, "a02b276e"),
    (0x28db2, "d8d466"),
    (0x28de6, "d8d466"),
    (0x28e26, "d8d466"),
    (0x28e5b, "d8d466"),
    (0x29540, "8b44240453"),
    (0x295f0, "8b44240453"),
    (0x296d0, "8b44240485"),
    (0x29760, "83ec188b41"),
    (0x29880, "8b410456be"),
    (0x298d0, "8b410456be"),
    (0x4a76d, "8a411f84c07512c744244c20030000c744245058020000eb2a3c017512c744244c00040000c744245000030000eb143c027510c744244c00050000c744245000040000"),
    (0x4b0ea, "a02b276e"),
    (0x506b1, "00040000"),
    (0x506c0, "0f85ff0100008b86900a0000"),
    (0x50757, "6a02518bcc"),
    (0x50bd6, "00040000"),
    (0x50be1, "7545"),
    (0x50ddc, "00040000"),
    (0x53d57, "f37512c744241820030000c744241c58020000eb2c83fe017512c744241800040000c744241c00030000eb1583fe027510c744241800050000c744241c00040000"),
    (0x5997b, "8a411f487427487412c744243c20030000c744244058020000eb22c744243c00050000c744244000040000eb10c744243c00040000c744244000030000"),
    (0x717ac, "8b7e308b562c"),
    (0x751f9, "83b3f9ff"),
    (0x760e8, "94a4f9ff"),
    (0x85a7c, "78026a"),
    (0x8a17c, "0f8514020000"),
    (0x8a09c, "893580266e00"),
    (0x11c8b, "14"),
    (0x11c92, "14"),
    (0x11c85, "8bce2bc883"),
    (0x29920, "8b41085356"),
    (0x29960, "8b41085356"),
    (0x85ab6, "8b148d30026a00"),
    (0x2a00e8, "50726f66756e646964616420646520636f6c6f72000000"),
    (0x4a7b3, "84c9"),
    (0x53d9e, "3bfb"),
    (0x599c1, "10"),
    (0x86a28, "85f6"),
    (0x8aa43, "3bf3"),
    (0x869e7, "85c07512c744244820030000c744244c58020000eb2b83f8017512c744244800040000c744244c00030000eb143bc37510c744244800050000c744244c00040000"),
    (0x8a9fc, "c37512c744242420030000c744242858020000eb2c83f8017512c744242400040000c744242800030000eb1583f8027510c744242400050000c744242800040000"),
];
pub const RSRC_TAIL: (usize, usize) = (0x2d3840, 0x2d4000);

pub fn has_mod_code(d: &[u8]) -> bool {
    let o = foff(CAVE_VA).unwrap();
    d.len() > o + 8 && d[o..o + 8] == hex(&CAVE_HEX[..16])[..]
}

pub fn recover_original(d: &[u8]) -> Vec<u8> {
    if !has_mod_code(d) || d.len() < RSRC_TAIL.1 {
        return vec![];
    }
    let mut out = d[..d.len().min(FILE_SIZE_113)].to_vec();
    for (o, b) in UNPATCH_REGIONS {
        let b = hex(b);
        out[o..o + b.len()].copy_from_slice(&b);
    }
    // the shortcuts' keys
    for s in &KEY_SITES {
        put(&mut out, s.va, &hex(s.orig));
    }
    for x in &mut out[RSRC_TAIL.0..RSRC_TAIL.1] {
        *x = 0;
    }
    if sha256(&out) == SHA_113_FX {
        out
    } else {
        vec![]
    }
}

// ---------------------------------------------------------------- game files

pub const BACKUP_DIR: &str = "respaldo_resoluciones";
pub const MANIFEST: &str = "manifiesto.txt";
pub const ARCHIVES: [&str; 4] = ["p2arch0_spa.cpr", "p2arch1_spa.cpr", "p2arch0.cpr", "p2arch1.cpr"];

/// Files the mod changes or adds, relative to the game folder (besides the program
/// and the per-resolution maps).
pub const DATA_FILES: [&str; 8] = [
    "scripts/accelMap.ini", "scripts/screenGame.ini", "scripts/textures.ini",
    "scripts/scrollmaps.ini", "images/HauptscreenA1280.bmp", "images/HauptscreenE1280.bmp",
    "images/Vollansichtskarte1280.bmp", "images/Vollansichtskarte.bmp",
];

/// A path relative to the game folder ("images/x.bmp") as a real path.
pub fn join(dir: &Path, rel: &str) -> PathBuf {
    let mut p = dir.to_path_buf();
    for part in rel.split('/') {
        p.push(part);
    }
    p
}

pub fn read(path: &Path) -> Vec<u8> {
    if !path.is_file() {
        return vec![];
    }
    fs::read(path).unwrap_or_default()
}

pub fn write(path: &Path, data: &[u8]) -> bool {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, data).is_ok() && path.is_file()
}

fn delete(path: &Path) {
    if path.is_dir() {
        let _ = fs::remove_dir(path);
    } else if path.exists() || path.is_symlink() {
        let _ = fs::remove_file(path);
    }
}

fn dir_is_empty(path: &Path) -> bool {
    path.is_dir() && fs::read_dir(path).map(|mut it| it.next().is_none()).unwrap_or(false)
}

/// One entry of the game's packed archive: (offset, size, flag).
pub type ArchiveEntry = (u32, u32, u32);

/// The game's packed archive (ASCARON_ARCHIVE V0.9): from 0x20, blocks of
/// {block_size (0x1000), used, count, data_size} + entries {offset, size, flag,
/// name\0}, followed by data_size bytes of file data; the next block comes after.
/// flag 1 = stored as is. Keys are lower-case names with backslashes.
pub fn archive_index(path: &Path) -> BTreeMap<String, ArchiveEntry> {
    use std::io::{Read, Seek, SeekFrom};
    let mut idx = BTreeMap::new();
    let Ok(mut f) = fs::File::open(path) else { return idx };
    let mut magic = [0u8; 15];
    if f.read_exact(&mut magic).is_err() || &magic != b"ASCARON_ARCHIVE" {
        return idx;
    }
    let length = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mut h: u64 = 0x20;
    let mut guard = 0;
    while h + 16 <= length && guard < 10000 {
        guard += 1;
        if f.seek(SeekFrom::Start(h)).is_err() {
            break;
        }
        let mut hd = [0u8; 16];
        if f.read_exact(&mut hd).is_err() {
            break;
        }
        let block = u32_at(&hd, 0) as u64;
        let count = u32_at(&hd, 8);
        let data_size = u32_at(&hd, 12) as u64;
        if block < 16 || count == 0 {
            break;
        }
        let mut dir = Vec::new();
        let _ = (&mut f).take(block - 16).read_to_end(&mut dir);
        let mut p = 0usize;
        for _ in 0..count {
            if p + 13 > dir.len() {
                break;
            }
            let mut e = p + 12;
            while e < dir.len() && dir[e] != 0 {
                e += 1;
            }
            let name = ascii(&dir[p + 12..e]).to_lowercase();
            idx.insert(name, (u32_at(&dir, p), u32_at(&dir, p + 4), u32_at(&dir, p + 8)));
            p = e + 1;
        }
        h += block + data_size;
    }
    idx
}

pub fn archive_read(path: &Path, entry: ArchiveEntry) -> Vec<u8> {
    use std::io::{Read, Seek, SeekFrom};
    if entry.2 != 1 {
        return vec![]; // stored some other way: not read
    }
    let Ok(mut f) = fs::File::open(path) else { return vec![] };
    if f.seek(SeekFrom::Start(entry.0 as u64)).is_err() {
        return vec![];
    }
    let mut out = Vec::new();
    let _ = f.take(entry.1 as u64).read_to_end(&mut out);
    out
}

/// rel -> "copiado" | "nuevo"
pub type Manifest = BTreeMap<String, String>;

pub fn read_manifest(game_dir: &Path) -> Manifest {
    let mut m = Manifest::new();
    let bdir = game_dir.join(BACKUP_DIR);
    let mf = bdir.join(MANIFEST);
    if mf.is_file() {
        let text = String::from_utf8_lossy(&read(&mf)).into_owned();
        for line in text.split('\n').filter(|l| !l.is_empty()) {
            let parts: Vec<&str> = strip(line).split('\t').collect();
            if parts.len() == 2 && !line.starts_with('#') {
                m.insert(parts[1].to_string(), parts[0].to_string());
            }
        }
    } else if bdir.join("Patrician3.exe").is_file() {
        // a backup from an earlier version of this tool (no list): what it holds is original
        m.insert("Patrician3.exe".into(), "copiado".into());
        for rel in DATA_FILES {
            if join(&bdir, rel).is_file() {
                m.insert(rel.into(), "copiado".into());
            }
        }
    }
    m
}

pub fn write_manifest(game_dir: &Path, m: &Manifest) -> bool {
    let mut lines: Vec<String> = vec![
        "# Archivos que cambió el mod de resoluciones de Patrician III.".into(),
        "# copiado = el original está guardado aquí; nuevo = no existía y se borra al restaurar.".into(),
    ];
    for (k, v) in m {
        lines.push(format!("{}\t{}", v, k));
    }
    write(&game_dir.join(BACKUP_DIR).join(MANIFEST), (lines.join("\n") + "\n").as_bytes())
}

pub fn is_installed(game_dir: &Path) -> bool {
    !read_manifest(game_dir).is_empty()
}

/// What a game folder holds: its archives and what an earlier install changed.
pub struct GameFolder {
    pub dir: PathBuf,
    pub archives: Vec<(PathBuf, BTreeMap<String, ArchiveEntry>)>,
    pub manifest: Manifest,
    /// the program already had the mod (copied by hand) and was rebuilt
    pub recovered: bool,
}

impl GameFolder {
    pub fn new(game_dir: &Path) -> Self {
        let mut archives = Vec::new();
        for a in ARCHIVES {
            let p = game_dir.join(a);
            if p.is_file() {
                let idx = archive_index(&p);
                if !idx.is_empty() {
                    archives.push((p, idx));
                }
            }
        }
        GameFolder { dir: game_dir.to_path_buf(), archives, manifest: read_manifest(game_dir), recovered: false }
    }

    pub fn backup_path(&self, rel: &str) -> PathBuf {
        join(&self.dir.join(BACKUP_DIR), rel)
    }

    fn state(&self, rel: &str) -> &str {
        self.manifest.get(rel).map(|s| s.as_str()).unwrap_or("")
    }

    /// The untouched original of a game file: the archive first (loose copies may be
    /// another mod), then the copy saved by an earlier install, then the loose file
    /// unless this tool created it.
    pub fn original(&self, rel: &str) -> Vec<u8> {
        let key = rel.replace('/', "\\").to_lowercase();
        for (path, idx) in &self.archives {
            if let Some(e) = idx.get(&key) {
                let d = archive_read(path, *e);
                if !d.is_empty() {
                    return d;
                }
            }
        }
        if self.state(rel) == "copiado" {
            let b = read(&self.backup_path(rel));
            if !b.is_empty() {
                return b;
            }
        }
        if self.state(rel) != "nuevo" {
            return read(&join(&self.dir, rel));
        }
        vec![]
    }

    pub fn original_exe(&mut self) -> Vec<u8> {
        if self.state("Patrician3.exe") == "copiado" {
            let b = read(&self.backup_path("Patrician3.exe"));
            if !b.is_empty() {
                return b;
            }
        }
        let cur = read(&self.dir.join("Patrician3.exe"));
        if has_mod_code(&cur) {
            let orig = recover_original(&cur);
            self.recovered = !orig.is_empty();
            return orig;
        }
        cur
    }
}

// ---------------------------------------------------------------- install / restore

pub struct Outcome {
    pub ok: bool,
    pub log: Vec<String>,
}

/// Whether the mod can be installed in this game folder: its original program (or the
/// one saved by an earlier install) must take every change. Err holds the reason.
pub fn check_game(game_dir: &Path) -> Result<(), String> {
    let mut g = GameFolder::new(game_dir);
    let exe = g.original_exe();
    if exe.is_empty() {
        return Err("Este Patrician3.exe ya está modificado por otro mod y no hay copia de seguridad.".into());
    }
    patch_exe(&exe, &DEFAULT_ENTRIES, Extras::default()).map(|_| ())
}

/// Builds every file of the mod from the game's own originals, in the order they are
/// written.
pub fn build_outputs(g: &mut GameFolder, entries: &[Res], extras: Extras, log: &mut Vec<String>) -> Option<Vec<(String, Vec<u8>)>> {
    let bad = validate(entries);
    if !bad.is_empty() {
        log.push(format!("✗ {}", bad));
        return None;
    }
    let exe = g.original_exe();
    if exe.is_empty() && g.dir.join("Patrician3.exe").is_file() {
        log.push("✗ Este Patrician3.exe ya está modificado por otra versión de un mod y no tiene copia de seguridad. Pon otra vez el original (vuelve a instalar el juego y el parche 1.13) y prueba de nuevo.".into());
        return None;
    }
    if exe.is_empty() {
        log.push(format!("✗ No encuentro Patrician3.exe en {}", g.dir.display()));
        return None;
    }
    if g.recovered {
        if g.archives.is_empty() {
            log.push("✗ El juego ya tiene una versión anterior de este mod copiada a mano y no encuentro p2arch0_spa.cpr para leer los originales.".into());
            return None;
        }
        log.push("✓ Este juego ya tenía una versión anterior del mod copiada a mano: he reconstruido el Patrician3.exe original (huella comprobada).".into());
    }
    if sha256(&exe) == SHA_113_FX {
        log.push("✓ Patrician3.exe es la versión 1.13 de FX (huella reconocida).".into());
    } else {
        log.push("! Este Patrician3.exe no es la copia 1.13 de FX conocida; lo reconozco por su contenido.".into());
    }
    let p = match patch_exe(&exe, entries, extras) {
        Ok(p) => p,
        Err(e) => {
            log.push(format!("✗ {}", e));
            return None;
        }
    };
    for c in &p.changes {
        log.push(format!("  · {}", c));
    }
    let mut outputs: Vec<(String, Vec<u8>)> = vec![("Patrician3.exe".into(), p.data)];
    let mut srcs: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    for rel in DATA_FILES {
        let d = g.original(rel);
        if d.is_empty() {
            log.push(format!("✗ No encuentro {} en el juego (ni suelto ni dentro de p2arch0_spa.cpr).", rel));
            return None;
        }
        srcs.insert(rel, d);
    }
    log.push(format!(
        "✓ Archivos originales leídos del juego{}",
        if g.archives.is_empty() { "." } else { " (de p2arch0_spa.cpr)." }
    ));
    for (name, rules) in ini_rules(entries) {
        let e = edit_ini(&srcs[format!("scripts/{}", name).as_str()], &rules);
        if !e.missing.is_empty() {
            log.push(format!("✗ En {} no encontré: {}", name, e.missing.join(", ")));
            return None;
        }
        log.push(format!("✓ scripts/{}: {} líneas ajustadas", name, e.changed));
        outputs.push((format!("scripts/{}", name), e.data));
    }
    for (rel, block) in [("scripts/accelMap.ini", map_accel_block(entries)), ("scripts/textures.ini", map_texture_block(entries))] {
        if let Some(o) = outputs.iter_mut().find(|(k, _)| k == rel) {
            o.1 = append_ini(&o.1, &block);
        }
    }
    match edit_scrollmaps(&srcs["scripts/scrollmaps.ini"], entries) {
        Some(d) => outputs.push(("scripts/scrollmaps.ini".into(), d)),
        None => {
            log.push("✗ No pude añadir los mapas a scripts/scrollmaps.ini".into());
            return None;
        }
    }
    log.push(format!("✓ Mapa a pantalla completa: {} secciones y texturas nuevas", entries.len() - 1));
    let rules = image_rules(entries);
    for ir in &rules {
        let src = &srcs[format!("images/{}", ir.src).as_str()];
        let out = match ir.mode {
            ImgMode::Copy => src.clone(),
            ImgMode::Canvas => map_canvas(src, ir.w, ir.h),
            ImgMode::Pad => chart_pad(src, ir.w, ir.h),
            ImgMode::Bar => resize_bmp8(src, ir.w, ir.h, true, BAR_CAP),
            ImgMode::Stretch => resize_bmp8(src, ir.w, ir.h, false, BAR_CAP),
        };
        if out.is_empty() {
            log.push(format!("✗ No pude preparar images/{}", ir.file));
            return None;
        }
        outputs.push((format!("images/{}", ir.file), out));
    }
    log.push(format!(
        "✓ {} imágenes preparadas (barra, panel, carta de navegación y un mapa por resolución)",
        rules.len()
    ));
    outputs.push(("activar_resoluciones.reg".into(), registry_file()));
    Some(outputs)
}

/// Installs the mod into the game folder. Backing up every file it replaces is
/// mandatory: if the backup can't be made, nothing is written.
pub fn install(game_dir: &Path, entries: &[Res], extras: Extras) -> Outcome {
    let mut g = GameFolder::new(game_dir);
    let mut log = Vec::new();
    let Some(outputs) = build_outputs(&mut g, entries, extras, &mut log) else {
        return Outcome { ok: false, log };
    };
    // 1) backup: files not saved yet (a reinstall keeps the first originals)
    let mut m = g.manifest.clone();
    let mut saved = 0;
    for (rel, _) in &outputs {
        if m.contains_key(rel) {
            continue;
        }
        let cur = join(game_dir, rel);
        // an earlier copy of the mod put in by hand: its loose files count as added by
        // the mod (the originals are in the game's archive), and the backup holds the
        // rebuilt original program
        if g.recovered && rel != "Patrician3.exe" {
            m.insert(rel.clone(), "nuevo".into());
            continue;
        }
        if cur.is_file() {
            let data = if g.recovered && rel == "Patrician3.exe" { g.original_exe() } else { read(&cur) };
            let bp = g.backup_path(rel);
            if !write(&bp, &data) || read(&bp) != data {
                log.push(format!("✗ No pude hacer la copia de seguridad de {}. No he cambiado nada.", rel));
                return Outcome { ok: false, log };
            }
            m.insert(rel.clone(), "copiado".into());
            saved += 1;
        } else {
            m.insert(rel.clone(), "nuevo".into());
        }
    }
    let images = game_dir.join("images");
    if g.recovered && images.is_dir() {
        // maps left by the hand-copied version for resolutions not in this list
        if let Ok(rd) = fs::read_dir(&images) {
            for f in rd.flatten() {
                if !f.path().is_file() {
                    continue;
                }
                let name = f.file_name().to_string_lossy().into_owned();
                let rel = format!("images/{}", name);
                if name.starts_with("Vollansichtskarte_") && name.ends_with(".bmp") && !m.contains_key(&rel) {
                    m.insert(rel, "nuevo".into());
                }
            }
        }
    }
    if !write_manifest(game_dir, &m) {
        log.push(format!(
            "✗ No pude escribir la copia de seguridad en {}. No he cambiado nada.",
            game_dir.join(BACKUP_DIR).display()
        ));
        return Outcome { ok: false, log };
    }
    log.push(format!("✓ Copia de seguridad de los originales en «{}» ({} archivos guardados ahora).", BACKUP_DIR, saved));
    // 2) the mod
    for (rel, data) in &outputs {
        if !write(&join(game_dir, rel), data) {
            log.push(format!("✗ No pude escribir {}. Usa «Restaurar originales» para deshacer.", rel));
            return Outcome { ok: false, log };
        }
    }
    // maps this tool added for resolutions no longer in the list: the game doesn't use them
    let stale: Vec<String> = m
        .iter()
        .filter(|(rel, state)| {
            state.as_str() == "nuevo"
                && rel.starts_with("images/Vollansichtskarte_")
                && rel.ends_with(".bmp")
                && !outputs.iter().any(|(o, _)| o == *rel)
        })
        .map(|(rel, _)| rel.clone())
        .collect();
    if !stale.is_empty() {
        let mut removed = 0;
        for rel in &stale {
            let path = join(game_dir, rel);
            delete(&path);
            if !path.exists() {
                m.remove(rel);
                removed += 1;
            }
        }
        write_manifest(game_dir, &m);
        log.push(format!("✓ Borrados {} mapas de resoluciones que ya no están en la lista.", removed));
    }
    let v = verify_exe(&read(&game_dir.join("Patrician3.exe")), entries, extras);
    if !v.ok {
        log.push("✗ La comprobación final del programa falló. Usa «Restaurar originales».".into());
        return Outcome { ok: false, log };
    }
    log.push(format!("✓ Instalado: el menú del juego tendrá {} resoluciones ({}).", v.count, v.labels.join(", ")));
    log.push(format!("✓ Saltar los vídeos de inicio: {}.", if extras.skip_intro { "sí" } else { "no" }));
    log.push(format!(
        "✓ Pantalla: {}.",
        match (extras.windowed, extras.borderless) {
            (false, _) => "completa",
            (true, false) => "ventana",
            (true, true) => "ventana sin bordes",
        }
    ));
    log.push("✓ Fotogramas por segundo: se eligen en el juego, en Opciones (antes «Profundidad de color»).".to_string());
    let keys: Vec<String> = SHORTCUTS
        .iter()
        .enumerate()
        .map(|(i, (name, _, _))| format!("{} → {}", name, key_name(extras.keys[i])))
        .collect();
    log.push(format!("✓ Atajos: {}.", keys.join(", ")));
    Outcome { ok: true, log }
}

/// Puts back every original saved by install() and takes away the files it added.
pub fn restore(game_dir: &Path) -> Outcome {
    let mut log = Vec::new();
    let m = read_manifest(game_dir);
    if m.is_empty() {
        log.push("✗ No hay ninguna copia de seguridad del mod en esta carpeta.".into());
        return Outcome { ok: false, log };
    }
    let bdir = game_dir.join(BACKUP_DIR);
    for (rel, state) in &m {
        if state == "copiado" {
            let data = read(&join(&bdir, rel));
            if data.is_empty() || !write(&join(game_dir, rel), &data) {
                log.push(format!("✗ No pude devolver {}. La copia sigue en {}.", rel, bdir.display()));
                return Outcome { ok: false, log };
            }
        }
    }
    for (rel, state) in &m {
        if state == "nuevo" {
            delete(&join(game_dir, rel));
        } else {
            delete(&join(&bdir, rel));
        }
    }
    delete(&bdir.join(MANIFEST));
    for sub in ["scripts", "images"] {
        for base in [bdir.clone(), game_dir.to_path_buf()] {
            let d = base.join(sub);
            if dir_is_empty(&d) {
                delete(&d);
            }
        }
    }
    if dir_is_empty(&bdir) {
        delete(&bdir);
    }
    log.push(format!("✓ Restaurado: el juego vuelve a estar como antes del mod ({} archivos).", m.len()));
    Outcome { ok: true, log }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs the untouched program in originales/ (local only, not in the repository);
    /// without it there is nothing to check.
    #[test]
    fn patch_and_recover_round_trip() {
        let src = read(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/originales/Patrician3.exe")));
        if sha256(&src) != SHA_113_FX {
            return;
        }
        let entries = [Res { w: 800, h: 600 }, Res { w: 1920, h: 1080 }, Res { w: 2560, h: 1440 }];
        // Pause → P, F5 → F9, F12 → N, M → K; the rest as in the game
        let moved: Keys = [b'P', 0x78, 0x75, 0x76, b'N', b'K'];
        for (skip_intro, windowed, borderless, keys) in [
            (true, false, false, DEFAULT_KEYS),
            (false, true, true, DEFAULT_KEYS),
            (true, true, true, moved),
            (false, false, false, moved),
        ] {
            let extras = Extras { skip_intro, windowed, borderless, keys };
            let p = patch_exe(&src, &entries, extras).expect("patch");
            let v = verify_exe(&p.data, &entries, extras);
            assert!(v.ok);
            assert_eq!(v.extras, extras);
            for h in &MENU_HOOKS {
                let mut j = jmp(h.va, MENU_VA + h.to);
                j[0] = h.op;
                assert_eq!(bytes_at(&p.data, h.va, 5), j.as_slice(), "hook 0x{:x}", h.va);
            }
            assert!(fps_in_options(&p.data));
            assert_eq!(recover_original(&p.data), src);
        }
    }

    /// Needs originales/Patrician3.exe, like the round trip.
    #[test]
    fn section_layout_matches_the_program() {
        let d = read(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/originales/Patrician3.exe")));
        if sha256(&d) != SHA_113_FX {
            return;
        }
        let pe = u32_at(&d, 0x3c) as usize;
        let count = u16::from_le_bytes([d[pe + 6], d[pe + 7]]) as usize;
        let opt = u16::from_le_bytes([d[pe + 20], d[pe + 21]]) as usize;
        let mut found = 0;
        for i in 0..count {
            let s = pe + 24 + opt + 40 * i;
            let name = ascii(&d[s..s + 8]);
            let (va, raw_size, raw) = (IMAGE_BASE + u32_at(&d, s + 12), u32_at(&d, s + 16), u32_at(&d, s + 20));
            match name.trim_end_matches('\0') {
                ".text" => assert_eq!((va, raw), (TEXT_VA, TEXT_VA - IMAGE_BASE)),
                ".data" => assert_eq!((va, raw, raw_size), (DATA_VA, DATA_VA - IMAGE_BASE, DATA_RAW_SIZE)),
                ".rsrc" => assert_eq!((va, raw, raw_size), (RSRC_VA, RSRC_RAW, RSRC_RAW_SIZE)),
                _ => continue,
            }
            found += 1;
        }
        assert_eq!(found, 3);
        assert_eq!(d.len(), FILE_SIZE_113);
        assert_eq!(FILE_SIZE_113, (RSRC_RAW + RSRC_RAW_SIZE) as usize);
    }

    #[test]
    fn file_offsets() {
        // .data with no bytes in the file
        assert_eq!(foff(DATA_FILE_END_VA - 1), Some(0x2ccfff));
        for va in [DATA_FILE_END_VA, 0x6d0000, 0x700000, RSRC_VA - 1] {
            assert_eq!(foff(va), None, "0x{:x}", va);
        }
        assert_eq!(foff(TEXT_VA - 1), None);
        assert_eq!(foff(RSRC_VA), Some(RSRC_RAW as usize));
        assert_eq!(foff(RSRC_VA + RSRC_RAW_SIZE + RSRC_GROW), None);
        // every patched address is in the file
        let vas = HOOKS.iter().map(|h| h.va)
            .chain(HOOKS.iter().map(|h| CAVE_VA + h.to))
            .chain(SITES.iter().map(|s| s.va))
            .chain(SMALL_PATCHES.iter().chain(&M_KEY_PATCHES).chain(&SKIP_INTRO_PATCHES)
                .chain(&WINDOWED_PATCHES).chain(&DEPTH_PATCHES).map(|p| p.va))
            .chain(KEY_SITES.iter().map(|k| k.va))
            .chain(MENU_HOOKS.iter().flat_map(|h| [h.va, MENU_VA + h.to]))
            .chain([CAVE_VA, N_VA, TBL_VA, LBLPTR_VA, LBLSTR_VA, FPSPTR_VA, FPSSTR_VA, FPSMS_VA,
                MENU_VA, BORDERLESS_VA, RESIZE_HOOK_VA]);
        for va in vas {
            assert!(foff(va).is_some(), "0x{:x}", va);
        }
        // and so is each patch's last byte
        for p in SMALL_PATCHES.iter().chain(&DEPTH_PATCHES) {
            assert!(foff(p.va + (p.new.len() / 2) as u32 - 1).is_some(), "0x{:x}", p.va);
        }
    }

    #[test]
    fn frame_rate_table() {
        // the texts fit the game's 12-byte slots, "Sin límite" in the game's code page
        let t = fps_table();
        assert_eq!(t.len(), FPS_CHOICES.len() * LABEL_ROOM);
        assert_eq!(&t[9 * LABEL_ROOM..9 * LABEL_ROOM + 10], b"Sin l\xedmite");
        assert_eq!(FPS_CHOICES[0].1, "50"); // the game's own rate stays the default
        // the tables fit the mod's area before the menu code
        assert!(FPSMS_VA + FPS_CHOICES.len() as u32 <= MENU_VA);
        assert!(FPSSTR_VA + (FPS_CHOICES.len() * LABEL_ROOM) as u32 <= FPSMS_VA);
        assert!(FPSPTR_VA + 4 * FPS_CHOICES.len() as u32 <= FPSSTR_VA);
        // shown in rising order, every rate once
        let shown: Vec<u32> = FPS_SHOWN.iter().map(|&i| FPS_CHOICES[i].1.parse().unwrap_or(u32::MAX)).collect();
        assert!(shown.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(fps_list_text(), "30, 50, 60, 75, 90, 100, 120, 144, 165, 240 y sin l\u{ed}mite");
        // the new row title takes the old one's room exactly
        for p in &DEPTH_PATCHES {
            assert_eq!(p.orig.len(), p.new.len(), "0x{:x}", p.va);
        }
    }

    #[test]
    fn keys_are_checked() {
        let mut k = DEFAULT_KEYS;
        assert!(validate_keys(&k).is_empty());
        k[1] = 0x7b; // F5's action on F12, which is taken
        assert!(!validate_keys(&k).is_empty());
        k[1] = b'S';
        assert!(!validate_keys(&k).is_empty());
        k[1] = 0x77; // F8 still opens the sea chart
        assert!(!validate_keys(&k).is_empty());
        k[1] = b'N';
        assert!(validate_keys(&k).is_empty());
        k[M] = b'N';
        assert!(!validate_keys(&k).is_empty());
        assert_eq!(key_from_name("pausa"), Some(0x13));
        assert_eq!(key_from_name("f11"), Some(0x7a));
        assert_eq!(key_from_name("F10"), None);
        assert_eq!(key_from_name("F8"), None);
    }

    #[test]
    fn taken_keys_swap() {
        let mut k = DEFAULT_KEYS;
        set_key(&mut k, 3, 0x75); // mail on F6: the fleet's info takes F7
        assert_eq!((k[2], k[3]), (0x76, 0x75));
        set_key(&mut k, M, b'Q');
        assert_eq!(k[M], b'Q');
        set_key(&mut k, M, b'Q');
        assert_eq!(k[M], b'Q');
        assert!(validate_keys(&k).is_empty());
    }
}
