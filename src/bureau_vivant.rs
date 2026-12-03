//! Bureau vivant : petites magies qui tournent en fond. Bureau saisonnier (139), poisson dans la barre des
//! tâches (141), fenêtres qui grelottent (144), fond d'écran selon l'heure (146), statistiques des raccourcis
//! (150), miaou à la clé USB (156), pile de la souris (157), transparence au survol (159), un fond par bureau
//! virtuel (161), couper le micro partout (163), barre des tâches arc-en-ciel (185), icônes cachées d'un
//! double-clic (186).
use crate::calque::{zone_travail, Calque};
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, RichText};
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Reglages {
    pub saisons: bool,
    pub fond_heure: bool,
    pub fond_par_bureau: bool,
    pub fonds_bureaux: Vec<String>,
    pub fond_origine: String,
    pub poisson: bool,
    pub frissons: bool,
    pub frissons_minutes: u32,
    pub stats_raccourcis: bool,
    pub miaou: bool,
    pub pile_souris: bool,
    pub transparence: bool,
    pub opacite: u8,
    pub micro: bool,
    pub arc_en_ciel: bool,
    pub couleurs_origine: Option<(u32, u32, Vec<u8>)>,
    pub double_clic: bool,
    pub icones_cachees: bool,
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages {
            saisons: false, fond_heure: false, fond_par_bureau: false, fonds_bureaux: vec![], fond_origine: String::new(), poisson: false,
            frissons: false, frissons_minutes: 5, stats_raccourcis: false, miaou: false, pile_souris: false, transparence: false, opacite: 210,
            micro: false, arc_en_ciel: false, couleurs_origine: None, double_clic: false, icones_cachees: false,
        }
    }
}

impl Reglages {
    fn fond_actif(&self) -> bool {
        self.saisons || self.fond_heure || self.fond_par_bureau
    }
}

/// Ce que le fil de fond montre à l'écran de réglages.
#[derive(Default)]
struct Etat {
    piles: Vec<(String, u32)>,
    piles_lues: bool,
    micro_coupe: Option<bool>,
    message: String,
    cpu: f32,
}

// ---------------------------------------------------------------------------------------------------
// Fil de fond
// ---------------------------------------------------------------------------------------------------

static DOUBLE_CLIC: Mutex<Option<(i32, i32)>> = Mutex::new(None);
static STATS: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
static COMPTER: AtomicBool = AtomicBool::new(false);
static GUETTER_CLICS: AtomicBool = AtomicBool::new(false);
static MICRO: AtomicBool = AtomicBool::new(false);
static FIL_CROCHETS: AtomicIsize = AtomicIsize::new(0);

fn nom_touche(vk: u32) -> Option<String> {
    Some(match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk)?.to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x08 => "Retour arrière".into(),
        0x09 => "Tab".into(),
        0x0D => "Entrée".into(),
        0x1B => "Échap".into(),
        0x20 => "Espace".into(),
        0x21 => "Page↑".into(),
        0x22 => "Page↓".into(),
        0x23 => "Fin".into(),
        0x24 => "Origine".into(),
        0x25 => "←".into(),
        0x26 => "↑".into(),
        0x27 => "→".into(),
        0x28 => "↓".into(),
        0x2C => "Impr écran".into(),
        0x2D => "Inser".into(),
        0x2E => "Suppr".into(),
        0xBA..=0xC0 | 0xDB..=0xDF => "symbole".into(),
        0x6A..=0x6F => "pavé".into(),
        _ => return None,
    })
}

unsafe extern "system" fn crochet_clavier(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 && COMPTER.load(Relaxed) && matches!(wp as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        let k = &*(lp as *const KBDLLHOOKSTRUCT);
        let bas = |v: u16| GetAsyncKeyState(v as i32) < 0;
        let (ctrl, alt, maj, win) = (bas(VK_CONTROL), bas(VK_MENU), bas(VK_SHIFT), bas(VK_LWIN) || bas(VK_RWIN));
        if ctrl || alt || win {
            if let Some(t) = nom_touche(k.vkCode) {
                let mut s = String::new();
                for (oui, n) in [(win, "Win+"), (ctrl, "Ctrl+"), (alt, "Alt+"), (maj, "Maj+")] {
                    if oui {
                        s.push_str(n);
                    }
                }
                s.push_str(&t);
                if let Ok(mut m) = STATS.lock() {
                    *m.get_or_insert_with(HashMap::new).entry(s).or_insert(0) += 1;
                }
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wp, lp)
}

unsafe extern "system" fn crochet_souris(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    static DERNIER: Mutex<(u32, i32, i32)> = Mutex::new((0, -100, -100));
    if code >= 0 && wp as u32 == WM_LBUTTONDOWN && GUETTER_CLICS.load(Relaxed) {
        let m = &*(lp as *const MSLLHOOKSTRUCT);
        if let Ok(mut d) = DERNIER.lock() {
            let proche = (m.pt.x - d.1).abs() < 5 && (m.pt.y - d.2).abs() < 5;
            if proche && m.time.wrapping_sub(d.0) <= GetDoubleClickTime() {
                *DOUBLE_CLIC.lock().unwrap() = Some((m.pt.x, m.pt.y));
                *d = (0, -100, -100);
            } else {
                *d = (m.time, m.pt.x, m.pt.y);
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wp, lp)
}

/// Un seul fil pour les crochets clavier / souris et le raccourci Ctrl+Alt+M (ils ont besoin d'une boucle de messages).
fn demarrer_crochets() {
    if FIL_CROCHETS.swap(1, Relaxed) != 0 {
        return;
    }
    std::thread::spawn(|| unsafe {
        // les crochets restent posés jusqu'à la fermeture d'Outils
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(crochet_clavier), std::ptr::null_mut(), 0);
        SetWindowsHookExW(WH_MOUSE_LL, Some(crochet_souris), std::ptr::null_mut(), 0);
        let mut micro_pris = false;
        let mut msg: MSG = std::mem::zeroed();
        loop {
            let veut = MICRO.load(Relaxed);
            if veut != micro_pris {
                if veut {
                    crate::outil::raccourci(std::ptr::null_mut(), 0x4D49, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x4D);
                } else {
                    UnregisterHotKey(std::ptr::null_mut(), 0x4D49);
                }
                micro_pris = veut;
            }
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_HOTKEY && msg.wParam == 0x4D49 {
                    std::thread::spawn(basculer_micro);
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            MsgWaitForMultipleObjects(0, std::ptr::null(), 0, 100, QS_ALLINPUT);
        }
    });
}

/// Coupe ou rallume le micro par défaut. Renvoie le nouvel état (true = coupé).
fn micro_muet(basculer: bool) -> Option<bool> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{eCapture, eCommunications, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let d = e.GetDefaultAudioEndpoint(eCapture, eCommunications).ok()?;
        let v: IAudioEndpointVolume = d.Activate(CLSCTX_ALL, None).ok()?;
        let mut m = v.GetMute().ok()?.as_bool();
        if basculer {
            m = !m;
            v.SetMute(m, std::ptr::null()).ok()?;
        }
        Some(m)
    }
}

fn basculer_micro() {
    match micro_muet(true) {
        Some(true) => {
            bip(&[(400.0, 0.12), (250.0, 0.18)]);
            crate::systeme::notifier_toujours("🎙 Micro coupé", "Ctrl+Alt+M pour le rallumer.");
        }
        Some(false) => {
            bip(&[(500.0, 0.12), (800.0, 0.15)]);
            crate::systeme::notifier_toujours("🎙 Micro rallumé", "Tout le monde t'entend à nouveau.");
        }
        None => {}
    }
}

const FREQ: u32 = 44_100;

fn jouer(v: Vec<f32>) {
    std::thread::spawn(move || {
        let Ok((_sortie, h)) = rodio::OutputStream::try_default() else { return };
        let duree = v.len() as f32 / FREQ as f32;
        if h.play_raw(rodio::buffer::SamplesBuffer::new(1, FREQ, v)).is_ok() {
            std::thread::sleep(Duration::from_secs_f32(duree + 0.2));
        }
    });
}

/// Petites notes (fréquence, durée).
fn bip(notes: &[(f32, f32)]) {
    let mut v = vec![];
    for &(f, d) in notes {
        let n = (d * FREQ as f32) as usize;
        for i in 0..n {
            let t = i as f32 / FREQ as f32;
            let env = (t * 80.0).min(1.0) * ((d - t) * 30.0).clamp(0.0, 1.0);
            v.push((t * f * std::f32::consts::TAU).sin() * 0.25 * env);
        }
    }
    jouer(v);
}

/// Un « miaou » synthétique : la hauteur monte puis redescend, le son s'assombrit sur le « ou ».
pub fn miaou() -> Vec<f32> {
    let d = 0.75;
    let n = (d * FREQ as f32) as usize;
    let mut phase = 0.0f32;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / FREQ as f32;
        let x = t / d;
        let f = 480.0 + 520.0 * (std::f32::consts::PI * x.powf(0.8)).sin();
        phase += f / FREQ as f32 * std::f32::consts::TAU;
        let clair = (1.0 - (x - 0.4).abs() * 1.8).clamp(0.15, 1.0);
        let mut s = 0.0;
        for k in 1..=6 {
            s += (phase * k as f32).sin() * clair.powi(k - 1) / k as f32;
        }
        let env = (t / 0.05).min(1.0) * ((d - t) / 0.25).clamp(0.0, 1.0);
        let vibrato = 1.0 + 0.06 * (t * 32.0).sin();
        v.push(s * 0.3 * env * vibrato);
    }
    v
}

fn cpu_ticks() -> (u64, u64) {
    use windows_sys::Win32::Foundation::FILETIME;
    let mut f = [FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }; 3];
    unsafe { windows_sys::Win32::System::Threading::GetSystemTimes(&mut f[0], &mut f[1], &mut f[2]) };
    let v = |x: &FILETIME| ((x.dwHighDateTime as u64) << 32) | x.dwLowDateTime as u64;
    (v(&f[0]), v(&f[1]) + v(&f[2]))
}

fn inactif_ms() -> u32 {
    unsafe {
        let mut l = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        GetLastInputInfo(&mut l);
        windows_sys::Win32::System::SystemInformation::GetTickCount().wrapping_sub(l.dwTime)
    }
}

fn classe(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, b.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

/// La liste des icônes du bureau (SysListView32) et sa fenêtre parente SHELLDLL_DefView.
fn liste_icones() -> Option<(HWND, HWND)> {
    unsafe {
        let mut vue = FindWindowExW(FindWindowW(w("Progman").as_ptr(), std::ptr::null()), std::ptr::null_mut(), w("SHELLDLL_DefView").as_ptr(), std::ptr::null());
        if vue.is_null() {
            // après un changement de fond, Windows la déplace parfois dans une fenêtre WorkerW
            let mut ww = FindWindowExW(std::ptr::null_mut(), std::ptr::null_mut(), w("WorkerW").as_ptr(), std::ptr::null());
            while !ww.is_null() && vue.is_null() {
                vue = FindWindowExW(ww, std::ptr::null_mut(), w("SHELLDLL_DefView").as_ptr(), std::ptr::null());
                ww = FindWindowExW(std::ptr::null_mut(), ww, w("WorkerW").as_ptr(), std::ptr::null());
            }
        }
        if vue.is_null() {
            return None;
        }
        let l = FindWindowExW(vue, std::ptr::null_mut(), w("SysListView32").as_ptr(), std::ptr::null());
        (!l.is_null()).then_some((l, vue))
    }
}

/// Position (coin haut-gauche, en pixels d'écran) de chaque icône du bureau.
fn positions_icones() -> Vec<(i32, i32)> {
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Memory::{VirtualAllocEx, VirtualFreeEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE};
    let Some((l, _)) = liste_icones() else { return vec![] };
    let mut v = vec![];
    unsafe {
        let n = SendMessageW(l, 0x1004, 0, 0).clamp(0, 300); // LVM_GETITEMCOUNT
        let mut pid = 0u32;
        GetWindowThreadProcessId(l, &mut pid);
        let p = OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE, 0, pid);
        if p.is_null() {
            return v;
        }
        let m = VirtualAllocEx(p, std::ptr::null(), 8, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        if !m.is_null() {
            for i in 0..n {
                SendMessageW(l, 0x1010, i as usize, m as isize); // LVM_GETITEMPOSITION
                let mut pt = POINT { x: 0, y: 0 };
                if ReadProcessMemory(p, m, &mut pt as *mut POINT as *mut _, 8, std::ptr::null_mut()) != 0 {
                    v.push((pt.x, pt.y));
                }
            }
            VirtualFreeEx(p, m, 0, MEM_RELEASE);
        }
        CloseHandle(p);
    }
    v
}

fn fond_actuel() -> String {
    let mut b = [0u16; 520];
    unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, 520, b.as_mut_ptr().cast(), 0) };
    let n = b.iter().position(|c| *c == 0).unwrap_or(0);
    String::from_utf16_lossy(&b[..n])
}

fn dossier() -> PathBuf {
    crate::outil::base().join("bureau_vivant")
}

fn melange(a: [u8; 3], b: [u8; 3], k: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8)
}

fn disque(img: &mut RgbaImage, cx: f32, cy: f32, rx: f32, ry: f32, c: [u8; 3], alpha: f32) {
    let (w, h) = img.dimensions();
    let (x0, x1) = ((cx - rx).max(0.0) as u32, ((cx + rx) as u32 + 1).min(w));
    let (y0, y1) = ((cy - ry).max(0.0) as u32, ((cy + ry) as u32 + 1).min(h));
    for y in y0..y1 {
        for x in x0..x1 {
            let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
            if dx * dx + dy * dy <= 1.0 {
                let p = img.get_pixel_mut(x, y);
                let a = p.0;
                let m = melange([a[0], a[1], a[2]], c, alpha);
                *p = Rgba([m[0], m[1], m[2], 255]);
            }
        }
    }
}

/// Teinte du ciel selon l'heure : (couleur, force).
fn teinte(h: f32) -> ([u8; 3], f32) {
    match h {
        h if !(6.0..21.0).contains(&h) => ([20, 30, 90], 0.45),
        h if h < 8.0 => ([255, 150, 100], 0.25 * (8.0 - h) / 2.0),
        h if h >= 18.0 => {
            let k = (h - 18.0) / 3.0;
            (melange([255, 130, 60], [40, 40, 110], k), 0.15 + 0.3 * k)
        }
        _ => ([255, 255, 255], 0.0),
    }
}

fn heure_locale() -> (f32, u32) {
    let s = crate::pressepapiers::maintenant_utc() + crate::pressepapiers::decalage();
    let (_, mois, _) = crate::pressepapiers::civil(s.div_euclid(86_400));
    ((s.rem_euclid(86_400)) as f32 / 3600.0, mois as u32)
}

/// Fabrique le fond d'écran à partir de l'image de base et le pose. Renvoie un message.
fn poser_fond(r: &Reglages, bureau: usize) -> Result<String, String> {
    let base = if r.fond_par_bureau { r.fonds_bureaux.get(bureau).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| r.fond_origine.clone()) } else { r.fond_origine.clone() };
    let (l, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN) as u32, GetSystemMetrics(SM_CYSCREEN) as u32) };
    let mut img = match image::open(&base) {
        Ok(i) => i.resize_to_fill(l, h, image::imageops::FilterType::Triangle).to_rgba8(),
        Err(_) => RgbaImage::from_pixel(l, h, Rgba([40, 90, 140, 255])),
    };
    let (heure, mois) = heure_locale();
    if r.fond_heure {
        let (c, k) = teinte(heure);
        if k > 0.0 {
            for p in img.pixels_mut() {
                let m = melange([p.0[0], p.0[1], p.0[2]], c, k);
                *p = Rgba([m[0], m[1], m[2], 255]);
            }
        }
    }
    if r.saisons {
        let saison = match mois {
            3..=5 => 0,
            6..=8 => 1,
            9..=11 => 2,
            _ => 3,
        };
        let mut graine = 12345u32;
        let mut hasard = || {
            graine ^= graine << 13;
            graine ^= graine >> 17;
            graine ^= graine << 5;
            (graine % 1000) as f32 / 1000.0
        };
        for (x, y) in positions_icones() {
            let (x, y) = (x as f32 + 37.0, y as f32 + 4.0); // centre de l'icône (grandes icônes ~ 75 px de large)
            match saison {
                0 => {
                    // printemps : fleurs
                    for _ in 0..4 {
                        let (fx, fy) = (x + (hasard() - 0.5) * 70.0, y + 48.0 + hasard() * 10.0);
                        let c = [[255, 180, 210], [255, 240, 120], [200, 170, 255]][(hasard() * 3.0) as usize % 3];
                        for k in 0..5 {
                            let a = k as f32 * 1.256;
                            disque(&mut img, fx + a.cos() * 4.0, fy + a.sin() * 4.0, 3.5, 3.5, c, 0.95);
                        }
                        disque(&mut img, fx, fy, 2.5, 2.5, [250, 200, 60], 1.0);
                    }
                }
                1 => {
                    // été : petits soleils et papillons
                    let (fx, fy) = (x + 30.0, y - 2.0);
                    disque(&mut img, fx, fy, 7.0, 7.0, [255, 210, 60], 0.9);
                    if hasard() < 0.5 {
                        let (bx, by) = (x - 28.0, y + 10.0 + hasard() * 20.0);
                        disque(&mut img, bx - 4.0, by, 4.0, 5.0, [120, 190, 255], 0.9);
                        disque(&mut img, bx + 4.0, by, 4.0, 5.0, [120, 190, 255], 0.9);
                    }
                }
                2 => {
                    // automne : des feuilles tombées sur l'icône et à ses pieds
                    for _ in 0..7 {
                        let (fx, fy) = (x + (hasard() - 0.5) * 70.0, y + hasard() * 60.0);
                        let c = [[220, 90, 30], [240, 160, 40], [180, 60, 30], [200, 130, 50]][(hasard() * 4.0) as usize % 4];
                        disque(&mut img, fx, fy, 6.0, 3.5, c, 0.92);
                    }
                }
                _ => {
                    // hiver : un bonnet de neige sur l'icône
                    disque(&mut img, x, y + 2.0, 30.0, 8.0, [250, 250, 255], 0.95);
                    for _ in 0..3 {
                        disque(&mut img, x + (hasard() - 0.5) * 50.0, y + 6.0 + hasard() * 4.0, 5.0, 6.0, [250, 250, 255], 0.95);
                    }
                }
            }
        }
    }
    let d = dossier();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    // deux noms en alternance : Windows ne recharge pas un fond qui garde le même nom
    let ancien = d.join("fond_a.png").exists();
    let (nouveau, autre) = if ancien { (d.join("fond_b.png"), d.join("fond_a.png")) } else { (d.join("fond_a.png"), d.join("fond_b.png")) };
    img.save(&nouveau).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(autre);
    crate::systeme::fond_bureau(&nouveau);
    Ok(format!("Fond mis à jour à {:02}h{:02}", heure as u32, (heure.fract() * 60.0) as u32))
}

fn est_le_notre(p: &str) -> bool {
    Path::new(p).starts_with(dossier())
}

// ---- registre (couleurs d'accent) ----

fn reg_lire(cle: &str, nom: &str) -> Option<Vec<u8>> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let (c, v) = (w(cle), w(nom));
        let mut n = 0u32;
        if RegGetValueW(HKEY_CURRENT_USER, c.as_ptr(), v.as_ptr(), RRF_RT_ANY, std::ptr::null_mut(), std::ptr::null_mut(), &mut n) != 0 {
            return None;
        }
        let mut b = vec![0u8; n as usize];
        if RegGetValueW(HKEY_CURRENT_USER, c.as_ptr(), v.as_ptr(), RRF_RT_ANY, std::ptr::null_mut(), b.as_mut_ptr().cast(), &mut n) != 0 {
            return None;
        }
        b.truncate(n as usize);
        Some(b)
    }
}

fn reg_ecrire(cle: &str, nom: &str, genre: u32, donnees: &[u8]) {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let (c, v) = (w(cle), w(nom));
        RegSetKeyValueW(HKEY_CURRENT_USER, c.as_ptr(), v.as_ptr(), genre, donnees.as_ptr().cast(), donnees.len() as u32);
    }
}

fn reg_dword(cle: &str, nom: &str) -> Option<u32> {
    reg_lire(cle, nom).filter(|b| b.len() >= 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

const DWM: &str = r"Software\Microsoft\Windows\DWM";
const PERSO: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";

fn prevenir_couleurs() {
    let s = w("ImmersiveColorSet");
    unsafe {
        let mut r = 0usize;
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, s.as_ptr() as isize, SMTO_ABORTIFHUNG, 200, &mut r);
    }
}

/// Couleur vive de teinte `h` (0 à 360°).
fn hsv(h: f32) -> [u8; 3] {
    let x = 1.0 - ((h / 60.0) % 2.0 - 1.0).abs();
    let (r, g, b) = match (h / 60.0) as u32 % 6 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    [(r * 230.0) as u8, (g * 230.0) as u8, (b * 230.0) as u8]
}

fn couleur_barre(c: [u8; 3]) {
    use windows_sys::Win32::System::Registry::{REG_BINARY, REG_DWORD};
    let abgr = 0xFF00_0000 | (c[2] as u32) << 16 | (c[1] as u32) << 8 | c[0] as u32;
    reg_ecrire(DWM, "AccentColor", REG_DWORD, &abgr.to_le_bytes());
    reg_ecrire(DWM, "ColorizationColor", REG_DWORD, &(0xC400_0000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).to_le_bytes());
    reg_ecrire(PERSO, "ColorPrevalence", REG_DWORD, &1u32.to_le_bytes());
    let mut palette = vec![];
    for k in 0..8 {
        let f = 1.3 - k as f32 * 0.12;
        palette.extend([0, 1, 2].map(|i| (c[i] as f32 * f).min(255.0) as u8));
        palette.push(0);
    }
    reg_ecrire(ACCENT, "AccentPalette", REG_BINARY, &palette);
    reg_ecrire(ACCENT, "AccentColorMenu", REG_DWORD, &abgr.to_le_bytes());
    prevenir_couleurs();
}

fn sauver_couleurs() -> (u32, u32, Vec<u8>) {
    (reg_dword(DWM, "AccentColor").unwrap_or(0xFFD77800), reg_dword(PERSO, "ColorPrevalence").unwrap_or(0), reg_lire(ACCENT, "AccentPalette").unwrap_or_default())
}

fn remettre_couleurs(o: &(u32, u32, Vec<u8>)) {
    use windows_sys::Win32::System::Registry::{REG_BINARY, REG_DWORD};
    reg_ecrire(DWM, "AccentColor", REG_DWORD, &o.0.to_le_bytes());
    reg_ecrire(ACCENT, "AccentColorMenu", REG_DWORD, &o.0.to_le_bytes());
    reg_ecrire(PERSO, "ColorPrevalence", REG_DWORD, &o.1.to_le_bytes());
    if !o.2.is_empty() {
        reg_ecrire(ACCENT, "AccentPalette", REG_BINARY, &o.2);
    }
    prevenir_couleurs();
}

// ---- transparence ----

fn fenetres_visibles() -> Vec<HWND> {
    unsafe extern "system" fn rappel(h: HWND, l: LPARAM) -> i32 {
        let v = &mut *(l as *mut Vec<HWND>);
        if IsWindowVisible(h) != 0 && IsIconic(h) == 0 && GetWindowTextLengthW(h) > 0 && (GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) == 0 {
            v.push(h);
        }
        1
    }
    let mut v: Vec<HWND> = vec![];
    unsafe { EnumWindows(Some(rappel), &mut v as *mut Vec<HWND> as isize) };
    v
}

fn alpha(h: HWND, a: u8, deja_couche: bool) {
    unsafe {
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        if a == 255 && !deja_couche {
            SetWindowLongW(h, GWL_EXSTYLE, (ex & !WS_EX_LAYERED) as i32);
        } else {
            if ex & WS_EX_LAYERED == 0 {
                SetWindowLongW(h, GWL_EXSTYLE, (ex | WS_EX_LAYERED) as i32);
            }
            SetLayeredWindowAttributes(h, 0, a, LWA_ALPHA);
        }
    }
}

// ---- piles ----

fn lire_piles() -> Vec<(String, u32)> {
    let script = "Get-PnpDevice -Status OK -ErrorAction SilentlyContinue | ForEach-Object { $b = (Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName '{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2' -ErrorAction SilentlyContinue).Data; if ($b -ne $null) { \"$($_.FriendlyName)|$b\" } }";
    let Ok(o) = std::process::Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]).creation_flags(CREATE_NO_WINDOW).output() else { return vec![] };
    let mut v: Vec<(String, u32)> = String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| {
        let (n, b) = l.trim().rsplit_once('|')?;
        Some((n.to_string(), b.trim().parse().ok()?))
    }).collect();
    v.sort();
    v.dedup_by(|a, b| a.0 == b.0);
    v
}

// ---- poisson ----

fn dessiner_poisson(vitesse: f32, t: f32, droite: bool) -> RgbaImage {
    let (l, h) = (90u32, 54u32);
    let mut img = RgbaImage::new(l, h);
    let ondule = (t * (2.0 + vitesse * 10.0)).sin();
    let (cx, cy) = (45.0, 30.0 + (t * 1.5).sin() * 2.0);
    let corps = [255, 140, 40];
    // queue
    for y in 0..h {
        for x in 0..l {
            let (xf, yf) = (x as f32, y as f32);
            let dx = if droite { xf - (cx - 30.0) } else { (cx + 30.0) - xf };
            if (0.0..16.0).contains(&dx) && (yf - cy - ondule * 3.0).abs() < dx * 0.75 {
                img.put_pixel(x, y, Rgba([230, 100, 30, 255]));
            }
        }
    }
    let mut d = |x: f32, y: f32, rx: f32, ry: f32, c: [u8; 4]| {
        for yy in 0..h {
            for xx in 0..l {
                let (a, b) = ((xx as f32 - x) / rx, (yy as f32 - y) / ry);
                if a * a + b * b <= 1.0 {
                    img.put_pixel(xx, yy, Rgba(c));
                }
            }
        }
    };
    d(cx, cy, 24.0, 14.0, [corps[0], corps[1], corps[2], 255]);
    d(cx, cy, 4.0, 13.0, [255, 250, 240, 255]);
    let oeil = if droite { cx + 13.0 } else { cx - 13.0 };
    d(oeil, cy - 4.0, 4.0, 4.0, [255, 255, 255, 255]);
    d(oeil + if droite { 1.0 } else { -1.0 }, cy - 4.0, 2.0, 2.0, [20, 20, 30, 255]);
    // bulles quand il travaille dur
    if vitesse > 0.3 {
        let k = (t * 2.0).fract();
        let bx = if droite { cx + 26.0 } else { cx - 26.0 };
        d(bx, cy - 8.0 - k * 20.0, 3.0, 3.0, [180, 220, 255, 200]);
    }
    img
}

fn moteur(r: Arc<Mutex<Reglages>>, etat: Arc<Mutex<Etat>>, changer_fond: Arc<AtomicBool>) {
    let mut lecteurs = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
    let mut dernier_fond = Instant::now() - Duration::from_secs(3600);
    let mut dernier_bureau = usize::MAX;
    let mut piles_quand = Instant::now() - Duration::from_secs(3600);
    let mut piles_prevenues: HashMap<String, u32> = HashMap::new();
    let piles_fil: Arc<Mutex<Option<Vec<(String, u32)>>>> = Arc::default();
    let mut frisson: Option<(HWND, RECT, Instant)> = None;
    let mut prochain_frisson = Instant::now();
    let mut transparentes: HashMap<isize, (u8, bool)> = HashMap::new();
    let mut teinte_arc = 0.0f32;
    let mut arc_quand = Instant::now();
    let mut stats_quand = Instant::now();
    let mut cpu_avant = cpu_ticks();
    let mut cpu_quand = Instant::now();
    let mut cpu = 0.0f32;
    let mut poisson: Option<(Calque, f32, f32)> = None;
    let debut = Instant::now();
    let mut tour = 0u64;
    loop {
        std::thread::sleep(Duration::from_millis(40));
        tour += 1;
        let c = r.lock().unwrap().clone();
        COMPTER.store(c.stats_raccourcis, Relaxed);
        GUETTER_CLICS.store(c.double_clic, Relaxed);
        MICRO.store(c.micro, Relaxed);
        if c.stats_raccourcis || c.double_clic || c.micro {
            demarrer_crochets();
        }
        // charge du processeur (chaque seconde)
        if cpu_quand.elapsed() > Duration::from_secs(1) {
            let n = cpu_ticks();
            let (repos, total) = (n.0 - cpu_avant.0, n.1 - cpu_avant.1);
            cpu = if total > 0 { 1.0 - repos as f32 / total as f32 } else { 0.0 };
            cpu_avant = n;
            cpu_quand = Instant::now();
            etat.lock().unwrap().cpu = cpu;
        }
        // 141 · poisson
        if c.poisson {
            let (calque, x, dir) = poisson.get_or_insert_with(|| (Calque::new("OutilsPoisson", true, &[]), 300.0, 1.0));
            let (g, _, d, bas) = zone_travail();
            let vitesse = ((cpu - 0.05) / 0.6).clamp(0.0, 1.0);
            *x += *dir * (0.3 + vitesse * 9.0);
            if *x < g as f32 + 50.0 || *x > d as f32 - 50.0 {
                *dir = -*dir;
                *x = x.clamp(g as f32 + 50.0, d as f32 - 50.0);
            }
            if tour % 2 == 0 {
                let img = dessiner_poisson(vitesse, debut.elapsed().as_secs_f32(), *dir > 0.0);
                calque.montrer(img, *x as i32 - 45, bas - 54);
            }
        } else if let Some((calque, ..)) = poisson.take() {
            calque.cacher();
        }
        // 144 · les fenêtres grelottent quand le PC s'ennuie
        let idle = inactif_ms();
        if let Some((h, rect, quand)) = frisson {
            let t = quand.elapsed().as_secs_f32();
            if t > 1.4 || idle < 500 {
                unsafe { SetWindowPos(h, std::ptr::null_mut(), rect.left, rect.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
                frisson = None;
                prochain_frisson = Instant::now() + Duration::from_secs(8);
            } else {
                let dx = ((t * 70.0).sin() * 4.0) as i32;
                let dy = ((t * 53.0).cos() * 2.0) as i32;
                unsafe { SetWindowPos(h, std::ptr::null_mut(), rect.left + dx, rect.top + dy, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
            }
        } else if c.frissons && idle as u64 > c.frissons_minutes.max(1) as u64 * 60_000 && Instant::now() > prochain_frisson {
            unsafe {
                let h = GetForegroundWindow();
                let mut rect: RECT = std::mem::zeroed();
                if !h.is_null() && IsZoomed(h) == 0 && IsIconic(h) == 0 && GetWindowRect(h, &mut rect) != 0 && !matches!(classe(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
                    frisson = Some((h, rect, Instant::now()));
                }
            }
            prochain_frisson = Instant::now() + Duration::from_secs(8);
        }
        if tour % 5 != 0 {
            continue;
        }
        // ---- toutes les 200 ms ----
        // 156 · miaou quand une clé USB arrive
        let l = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
        if l != lecteurs {
            let nouveaux = l & !lecteurs;
            lecteurs = l;
            for k in 0..26 {
                if nouveaux & (1 << k) != 0 {
                    let racine = format!("{}:\\", (b'A' + k as u8) as char);
                    let amovible = unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(w(&racine).as_ptr()) } == 2;
                    if amovible && c.miaou {
                        jouer(miaou());
                        crate::systeme::notifier("🐱 Miaou !", &format!("Une clé USB vient d'arriver ({racine})."));
                    }
                }
            }
        }
        // 159 · transparence : la fenêtre sous la souris et la fenêtre active restent nettes
        if c.transparence {
            unsafe {
                let mut p = POINT { x: 0, y: 0 };
                GetCursorPos(&mut p);
                let dessous = GetAncestor(WindowFromPoint(p), GA_ROOT);
                let active = GetForegroundWindow();
                for h in fenetres_visibles() {
                    if matches!(classe(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
                        continue;
                    }
                    let voulu = if h == dessous || h == active { 255 } else { c.opacite.max(60) };
                    let cle = h as isize;
                    let actuel = transparentes.get(&cle).map(|x| x.0).unwrap_or(255);
                    if actuel != voulu {
                        let deja = transparentes.get(&cle).map(|x| x.1).unwrap_or_else(|| GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_LAYERED != 0);
                        alpha(h, voulu, deja);
                        transparentes.insert(cle, (voulu, deja));
                    }
                }
            }
        } else if !transparentes.is_empty() {
            for (h, (a, deja)) in transparentes.drain() {
                if a != 255 && unsafe { IsWindow(h as HWND) } != 0 {
                    alpha(h as HWND, 255, deja);
                }
            }
        }
        // 186 · double-clic sur le bureau : cacher / montrer les icônes
        if let Some((x, y)) = DOUBLE_CLIC.lock().unwrap().take() {
            if c.double_clic {
                if let Some((liste, vue)) = liste_icones() {
                    unsafe {
                        let sous = WindowFromPoint(POINT { x, y });
                        let visibles = IsWindowVisible(liste) != 0;
                        if visibles && sous == liste {
                            std::thread::sleep(Duration::from_millis(120));
                            // un double-clic sur une icône la sélectionne : on ne cache que sur le vide
                            if SendMessageW(liste, 0x1032, 0, 0) == 0 {
                                ShowWindow(liste, SW_HIDE);
                                r.lock().unwrap().icones_cachees = true;
                            }
                        } else if !visibles && (sous == vue || matches!(classe(sous).as_str(), "WorkerW" | "Progman" | "SHELLDLL_DefView")) {
                            ShowWindow(liste, SW_SHOW);
                            r.lock().unwrap().icones_cachees = false;
                        }
                    }
                }
            }
        }
        if tour % 25 != 0 {
            continue;
        }
        // ---- toutes les secondes ----
        // 161 · un fond par bureau virtuel, 146 · selon l'heure, 139 · saisons
        let (_, bureau) = if c.fond_par_bureau { crate::bureau::bureaux() } else { (vec![], 0) };
        let a_faire = changer_fond.swap(false, Relaxed) || (c.fond_actif() && (dernier_fond.elapsed() > Duration::from_secs(600) || (c.fond_par_bureau && bureau != dernier_bureau)));
        if a_faire {
            dernier_bureau = bureau;
            dernier_fond = Instant::now();
            if c.fond_actif() {
                let m = match poser_fond(&c, bureau) {
                    Ok(m) => m,
                    Err(e) => format!("Fond : {e}"),
                };
                etat.lock().unwrap().message = m;
            } else if !c.fond_origine.is_empty() && est_le_notre(&fond_actuel()) {
                crate::systeme::fond_bureau(Path::new(&c.fond_origine));
                etat.lock().unwrap().message = "Fond d'origine remis".into();
            }
        }
        // 185 · barre des tâches arc-en-ciel
        if c.arc_en_ciel {
            if c.couleurs_origine.is_none() {
                r.lock().unwrap().couleurs_origine = Some(sauver_couleurs());
                enregistrer("bureau_vivant", &*r.lock().unwrap());
            }
            if arc_quand.elapsed() > Duration::from_secs(2) {
                arc_quand = Instant::now();
                teinte_arc = (teinte_arc + 24.0) % 360.0;
                couleur_barre(hsv(teinte_arc));
            }
        } else if let Some(o) = c.couleurs_origine.clone() {
            remettre_couleurs(&o);
            let mut g = r.lock().unwrap();
            g.couleurs_origine = None;
            enregistrer("bureau_vivant", &*g);
        }
        // 157 · piles des souris et casques Bluetooth (tous les quarts d'heure)
        if c.pile_souris && piles_quand.elapsed() > Duration::from_secs(900) {
            piles_quand = Instant::now();
            let f = piles_fil.clone();
            std::thread::spawn(move || *f.lock().unwrap() = Some(lire_piles()));
        }
        if let Some(v) = piles_fil.lock().unwrap().take() {
            for (n, p) in &v {
                if *p <= 15 && piles_prevenues.get(n).is_none_or(|avant| *avant > 15 || p + 5 <= *avant) {
                    crate::systeme::notifier_toujours("🔋 Pile presque vide", &format!("{n} : plus que {p} %. Pense à la recharger !"));
                }
                piles_prevenues.insert(n.clone(), *p);
            }
            let mut e = etat.lock().unwrap();
            e.piles = v;
            e.piles_lues = true;
        }
        // 150 · statistiques des raccourcis (enregistrées chaque minute)
        if stats_quand.elapsed() > Duration::from_secs(60) {
            stats_quand = Instant::now();
            if let Some(nouveaux) = STATS.lock().unwrap().take() {
                let mut tout: HashMap<String, u64> = charger("raccourcis_stats");
                for (k, n) in nouveaux {
                    *tout.entry(k).or_insert(0) += n;
                }
                enregistrer("raccourcis_stats", &tout);
            }
        }
        if c.micro && tour % 125 == 0 {
            etat.lock().unwrap().micro_coupe = micro_muet(false);
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// L'onglet
// ---------------------------------------------------------------------------------------------------

pub struct BureauVivant {
    r: Arc<Mutex<Reglages>>,
    etat: Arc<Mutex<Etat>>,
    changer_fond: Arc<AtomicBool>,
}

impl BureauVivant {
    pub fn new() -> Self {
        let r: Reglages = charger("bureau_vivant");
        // si Outils s'est fermé pendant que les icônes étaient cachées, on les remet
        if r.icones_cachees && !r.double_clic {
            if let Some((l, _)) = liste_icones() {
                unsafe { ShowWindow(l, SW_SHOW) };
            }
        }
        let r = Arc::new(Mutex::new(r));
        let etat: Arc<Mutex<Etat>> = Arc::default();
        let changer_fond = Arc::new(AtomicBool::new(false));
        let (r2, e2, c2) = (r.clone(), etat.clone(), changer_fond.clone());
        std::thread::spawn(move || moteur(r2, e2, c2));
        BureauVivant { r, etat, changer_fond }
    }
}

fn ligne(ui: &mut egui::Ui, v: &mut bool, titre: &str, aide: &str) -> bool {
    let avant = *v;
    ui.checkbox(v, RichText::new(titre).size(15.0).strong());
    ui.indent(titre, |ui| ui.weak(aide));
    avant != *v
}

impl Outil for BureauVivant {
    fn nom(&self) -> &'static str {
        "🪄 Bureau vivant"
    }
    fn cat(&self) -> Cat {
        Cat::Systeme
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Bureau vivant");
        ui.weak("De petites magies qui tournent en fond tant qu'Outils est ouvert. Tout se défait en décochant.");
        let mut r = self.r.lock().unwrap().clone();
        let avant = r.clone();
        let mut fond_change = false;
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(6.0);
            ui.label(RichText::new("🖼 Fond d'écran").size(17.0));
            fond_change |= ligne(ui, &mut r.saisons, "🍂 Bureau saisonnier", "Les icônes se couvrent de feuilles en automne, de neige en hiver, de fleurs au printemps et de soleils en été.");
            fond_change |= ligne(ui, &mut r.fond_heure, "🌅 Couleurs selon l'heure", "Le fond se teinte d'orange au lever et au coucher du soleil, et de bleu nuit le soir.");
            fond_change |= ligne(ui, &mut r.fond_par_bureau, "🗂 Un fond par bureau virtuel", "Chaque bureau (Win+Ctrl+← →) garde son propre fond.");
            if r.fond_par_bureau {
                let (noms, actuel) = crate::bureau::bureaux();
                ui.indent("fonds", |ui| {
                    for (k, (_, nom)) in noms.iter().enumerate() {
                        if r.fonds_bureaux.len() <= k {
                            r.fonds_bureaux.resize(k + 1, String::new());
                        }
                        ui.horizontal(|ui| {
                            ui.label(format!("{}{nom} :", if k == actuel { "▶ " } else { "" }));
                            let f = &r.fonds_bureaux[k];
                            ui.weak(if f.is_empty() { "fond de départ".to_string() } else { Path::new(f).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default() });
                            if ui.small_button("Choisir…").clicked() {
                                if let Some(p) = rfd::FileDialog::new().add_filter("Images", &["jpg", "jpeg", "png", "bmp", "webp"]).pick_file() {
                                    r.fonds_bureaux[k] = p.display().to_string();
                                    fond_change = true;
                                }
                            }
                        });
                    }
                });
            }
            if r.fond_actif() || avant.fond_actif() {
                ui.horizontal(|ui| {
                    if ui.small_button("🔄 Refaire le fond maintenant").clicked() {
                        fond_change = true;
                    }
                    ui.weak(self.etat.lock().unwrap().message.clone());
                });
            }
            ui.add_space(8.0);
            ui.label(RichText::new("🐠 Animations").size(17.0));
            ligne(ui, &mut r.poisson, "🐟 Poisson dans la barre des tâches", "Il somnole quand le PC se repose et nage d'autant plus vite que le processeur travaille.");
            ui.indent("cpu", |ui| ui.weak(format!("Processeur en ce moment : {:.0} %", self.etat.lock().unwrap().cpu * 100.0)));
            ligne(ui, &mut r.frissons, "🥶 Les fenêtres grelottent", "Quand personne ne touche au PC, la fenêtre devant grelotte de froid de temps en temps.");
            if r.frissons {
                ui.indent("fr", |ui| {
                    crate::outil::curseur(ui, egui::Slider::new(&mut r.frissons_minutes, 1..=30).text("minutes sans bouger"));
                });
            }
            ligne(ui, &mut r.arc_en_ciel, "🌈 Barre des tâches arc-en-ciel", "La couleur d'accent de Windows (barre des tâches, menu Démarrer) change doucement. Ta couleur revient quand tu décoches.");
            ui.add_space(8.0);
            ui.label(RichText::new("🖱 Pratique").size(17.0));
            ligne(ui, &mut r.double_clic, "👆 Double-clic sur le bureau : cacher les icônes", "Un double-clic sur un coin vide du bureau cache toutes les icônes, un autre les fait revenir.");
            ligne(ui, &mut r.transparence, "👻 Fenêtres transparentes, sauf celle sous la souris", "Les fenêtres d'arrière-plan deviennent un peu transparentes ; celle que tu survoles et celle où tu travailles restent nettes.");
            if r.transparence {
                ui.indent("op", |ui| {
                    crate::outil::curseur(ui, egui::Slider::new(&mut r.opacite, 80..=245).text("opacité des autres"));
                });
            }
            ligne(ui, &mut r.micro, "🎙 Ctrl+Alt+M coupe le micro partout", "Un seul raccourci pour couper ou rallumer ton micro, quelle que soit l'appli (Discord, Teams, jeux…).");
            if r.micro {
                ui.indent("mic", |ui| {
                    ui.horizontal(|ui| {
                        match self.etat.lock().unwrap().micro_coupe {
                            Some(true) => ui.colored_label(egui::Color32::from_rgb(240, 90, 80), "Micro coupé"),
                            Some(false) => ui.label("Micro allumé"),
                            None => ui.weak("…"),
                        };
                        if ui.small_button("Basculer").clicked() {
                            std::thread::spawn(basculer_micro);
                        }
                    });
                });
            }
            ligne(ui, &mut r.miaou, "🐱 Miaou quand une clé USB est branchée", "Le PC miaule à chaque clé USB ou carte mémoire qui arrive.");
            ui.indent("mi", |ui| {
                if ui.small_button("▶ Écouter le miaou").clicked() {
                    jouer(miaou());
                }
            });
            ligne(ui, &mut r.pile_souris, "🔋 Alerte pile faible (souris, clavier, casque Bluetooth)", "Vérifie tous les quarts d'heure et te prévient sous 15 %.");
            if r.pile_souris {
                let e = self.etat.lock().unwrap();
                ui.indent("piles", |ui| {
                    if !e.piles_lues {
                        ui.weak("Lecture des piles…");
                    } else if e.piles.is_empty() {
                        ui.weak("Aucun appareil ne donne sa pile à Windows (les souris à petit dongle USB ne le font souvent pas).");
                    }
                    for (n, p) in &e.piles {
                        ui.label(format!("{} {n} : {p} %", if *p <= 15 { "🪫" } else { "🔋" }));
                    }
                });
            }
            ligne(ui, &mut r.stats_raccourcis, "📊 Compter mes raccourcis clavier", "Compte seulement les combinaisons (Ctrl+C, Alt+Tab…), jamais ce que tu tapes. Les chiffres sont dans « ⌨ Raccourcis : stats et jeu ».");
        });
        if r.fond_actif() && !avant.fond_actif() {
            let f = fond_actuel();
            if !est_le_notre(&f) {
                r.fond_origine = f;
            }
        }
        if r != avant {
            *self.r.lock().unwrap() = r.clone();
            enregistrer("bureau_vivant", &r);
        }
        if fond_change {
            self.changer_fond.store(true, Relaxed);
        }
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }
}

// ---------------------------------------------------------------------------------------------------
// 150 · Statistiques des raccourcis, 151 · apprendre les raccourcis en jouant
// ---------------------------------------------------------------------------------------------------

/// (raccourci, ce qu'il fait, touches egui pour le reconnaître : ctrl, alt, maj, touche)
const QUIZ: [(&str, &str, bool, bool, bool, egui::Key); 24] = [
    ("Ctrl+C", "Copier", true, false, false, egui::Key::C),
    ("Ctrl+V", "Coller", true, false, false, egui::Key::V),
    ("Ctrl+X", "Couper", true, false, false, egui::Key::X),
    ("Ctrl+Z", "Annuler la dernière action", true, false, false, egui::Key::Z),
    ("Ctrl+Y", "Rétablir ce qu'on a annulé", true, false, false, egui::Key::Y),
    ("Ctrl+A", "Tout sélectionner", true, false, false, egui::Key::A),
    ("Ctrl+S", "Enregistrer", true, false, false, egui::Key::S),
    ("Ctrl+F", "Chercher dans la page", true, false, false, egui::Key::F),
    ("Ctrl+P", "Imprimer", true, false, false, egui::Key::P),
    ("Ctrl+N", "Nouvelle fenêtre ou nouveau document", true, false, false, egui::Key::N),
    ("Ctrl+T", "Nouvel onglet dans le navigateur", true, false, false, egui::Key::T),
    ("Ctrl+W", "Fermer l'onglet", true, false, false, egui::Key::W),
    ("Ctrl+Maj+T", "Rouvrir l'onglet fermé par erreur", true, false, true, egui::Key::T),
    ("Ctrl+R", "Recharger la page", true, false, false, egui::Key::R),
    ("Ctrl+L", "Aller dans la barre d'adresse", true, false, false, egui::Key::L),
    ("Ctrl+D", "Ajouter la page aux favoris", true, false, false, egui::Key::D),
    ("Ctrl+B", "Mettre en gras", true, false, false, egui::Key::B),
    ("Ctrl+I", "Mettre en italique", true, false, false, egui::Key::I),
    ("Ctrl+U", "Souligner", true, false, false, egui::Key::U),
    ("Ctrl+O", "Ouvrir un fichier", true, false, false, egui::Key::O),
    ("Ctrl+Maj+N", "Nouveau dossier dans l'explorateur", true, false, true, egui::Key::N),
    ("Ctrl+H", "Historique du navigateur", true, false, false, egui::Key::H),
    ("Ctrl+Plus", "Zoomer", true, false, false, egui::Key::Plus),
    ("Ctrl+Moins", "Dézoomer", true, false, false, egui::Key::Minus),
];

/// Raccourcis de Windows qu'on ne peut pas taper dans le jeu (Windows les prend avant) : posés en QCM.
const QCM: [(&str, &str); 10] = [
    ("Alt+Tab", "Passer d'une fenêtre à l'autre"),
    ("Win+D", "Montrer le bureau"),
    ("Win+E", "Ouvrir l'explorateur de fichiers"),
    ("Win+L", "Verrouiller le PC"),
    ("Win+V", "Historique du presse-papiers"),
    ("Win+Maj+S", "Capturer une partie de l'écran"),
    ("Win+.", "Choisir un émoji"),
    ("Ctrl+Maj+Échap", "Gestionnaire des tâches"),
    ("Alt+F4", "Fermer la fenêtre"),
    ("Win+←", "Coller la fenêtre à gauche de l'écran"),
];

pub struct Raccourcis {
    onglet: usize,
    question: usize,
    qcm: bool,
    choix: Vec<usize>,
    points: u32,
    serie: u32,
    meilleure: u32,
    retour: Option<(bool, String, Instant)>,
    graine: u64,
    debut: Instant,
}

impl Raccourcis {
    pub fn new() -> Self {
        let mut r = Raccourcis { onglet: 0, question: 0, qcm: false, choix: vec![], points: 0, serie: 0, meilleure: charger("raccourcis_record"), retour: None, graine: crate::pressepapiers::maintenant_utc() as u64 | 1, debut: Instant::now() };
        r.suivante();
        r
    }
    fn hasard(&mut self, n: usize) -> usize {
        self.graine ^= self.graine << 13;
        self.graine ^= self.graine >> 7;
        self.graine ^= self.graine << 17;
        (self.graine % n as u64) as usize
    }
    fn suivante(&mut self) {
        self.qcm = self.hasard(4) == 0;
        if self.qcm {
            self.question = self.hasard(QCM.len());
            let mut c = vec![self.question];
            while c.len() < 4 {
                let k = self.hasard(QCM.len());
                if !c.contains(&k) {
                    c.push(k);
                }
            }
            for i in (1..4).rev() {
                let j = self.hasard(i + 1);
                c.swap(i, j);
            }
            self.choix = c;
        } else {
            self.question = self.hasard(QUIZ.len());
        }
        self.debut = Instant::now();
    }
    fn reponse(&mut self, bon: bool, texte: String) {
        if bon {
            self.serie += 1;
            self.points += 10 + (10.0 - self.debut.elapsed().as_secs_f32()).max(0.0) as u32;
            if self.serie > self.meilleure {
                self.meilleure = self.serie;
                enregistrer("raccourcis_record", &self.meilleure);
            }
        } else {
            self.serie = 0;
        }
        self.retour = Some((bon, texte, Instant::now()));
        self.suivante();
    }
}

impl Outil for Raccourcis {
    fn nom(&self) -> &'static str {
        "⌨ Raccourcis : stats et jeu"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.onglet, 0, RichText::new("🎮 Apprendre en jouant").size(16.0));
            ui.selectable_value(&mut self.onglet, 1, RichText::new("📊 Mes raccourcis").size(16.0));
        });
        ui.separator();
        if self.onglet == 1 {
            let mut v: Vec<(String, u64)> = charger::<HashMap<String, u64>>("raccourcis_stats").into_iter().collect();
            if let Some(m) = STATS.lock().unwrap().as_ref() {
                for (k, n) in m {
                    match v.iter_mut().find(|x| &x.0 == k) {
                        Some(x) => x.1 += n,
                        None => v.push((k.clone(), *n)),
                    }
                }
            }
            v.sort_by(|a, b| b.1.cmp(&a.1));
            if v.is_empty() {
                ui.label("Rien de compté pour l'instant.");
                ui.weak("Active « 📊 Compter mes raccourcis clavier » dans 🪄 Bureau vivant. Seules les combinaisons sont comptées, jamais le texte tapé.");
                return;
            }
            let max = v[0].1.max(1) as f32;
            let total: u64 = v.iter().map(|x| x.1).sum();
            ui.label(format!("{total} raccourcis utilisés, {} différents", v.len()));
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (k, n) in v.iter().take(40) {
                    ui.horizontal(|ui| {
                        ui.add_sized([130.0, 20.0], egui::Label::new(RichText::new(k).monospace()));
                        let (r, _) = ui.allocate_exact_size(egui::vec2(260.0 * *n as f32 / max, 14.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, 3.0, egui::Color32::from_rgb(90, 150, 230));
                        ui.label(n.to_string());
                    });
                }
            });
            let connus: Vec<&str> = v.iter().map(|x| x.0.as_str()).collect();
            let a_decouvrir: Vec<&str> = QUIZ.iter().map(|q| q.0).filter(|q| !connus.contains(q)).take(5).collect();
            if !a_decouvrir.is_empty() {
                ui.separator();
                ui.label(format!("À essayer : {}", a_decouvrir.join(", ")));
            }
            return;
        }
        ui.label(format!("Score {} · série {} · meilleure série {}", self.points, self.serie, self.meilleure));
        ui.add_space(10.0);
        if self.qcm {
            let (_, quoi) = QCM[self.question];
            ui.label(RichText::new(format!("Quel raccourci pour : {quoi} ?")).size(24.0).strong());
            ui.add_space(8.0);
            let choix = self.choix.clone();
            for k in choix {
                if ui.add(egui::Button::new(RichText::new(QCM[k].0).size(20.0).monospace()).min_size(egui::vec2(220.0, 36.0))).clicked() {
                    let bon = k == self.question;
                    let t = format!("{} = {}", QCM[self.question].0, QCM[self.question].1);
                    self.reponse(bon, t);
                    break;
                }
            }
        } else {
            let (racc, quoi, ctrl, alt, maj, touche) = QUIZ[self.question];
            ui.label(RichText::new(format!("Fais : {quoi}")).size(26.0).strong());
            ui.weak("Tape le raccourci au clavier maintenant (cet écran ne fait rien d'autre).");
            let tape = ui.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key { key, pressed: true, modifiers, .. } if modifiers.ctrl || modifiers.alt || modifiers.command => Some((*key, modifiers.ctrl || modifiers.command, modifiers.alt, modifiers.shift)),
                    _ => None,
                })
            });
            if let Some((k, c, a, m)) = tape {
                let bon = k == touche && c == ctrl && a == alt && m == maj;
                self.reponse(bon, format!("{racc} = {quoi}"));
            }
            if ui.button("Je ne sais pas").clicked() {
                self.reponse(false, format!("{racc} = {quoi}"));
            }
        }
        if let Some((bon, t, quand)) = &self.retour {
            if quand.elapsed() < Duration::from_secs(4) {
                ui.add_space(10.0);
                ui.label(RichText::new(format!("{} {t}", if *bon { "✔ Bravo !" } else { "✘ C'était" })).size(18.0).color(if *bon { egui::Color32::from_rgb(110, 210, 120) } else { egui::Color32::from_rgb(240, 110, 100) }));
            }
        }
        ui.ctx().request_repaint_after(Duration::from_millis(300));
    }
}
