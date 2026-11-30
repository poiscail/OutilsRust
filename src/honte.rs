//! 🏆 Mur de la honte des applis : pendant la semaine, Outils note quelle appli a mangé le plus de RAM,
//! fait chauffer le processeur, ne répondait plus ou a planté, et leur remet des médailles.
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Note {
    /// Mémoire la plus haute vue (Mo).
    pub ram_max: u64,
    /// Temps de processeur utilisé cette semaine (secondes).
    pub cpu_s: f64,
    /// Nombre de relevés où l'appli prenait plus d'un quart du processeur.
    pub chauffe: u32,
    /// Nombre de relevés où une de ses fenêtres ne répondait plus.
    pub gele: u32,
    pub plantages: u32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Semaine {
    numero: u64,
    apps: BTreeMap<String, Note>,
    releves: u32,
    /// Podium de la semaine d'avant (médaille, appli).
    avant: Vec<(String, String)>,
}

fn semaine_actuelle() -> u64 {
    // les semaines commencent le lundi (le 1er janvier 1970 était un jeudi)
    (SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) / 86_400 + 3) / 7
}

/// Appli → (temps processeur total en secondes, mémoire en octets).
#[cfg(windows)]
fn processus() -> HashMap<u32, (String, f64, u64)> {
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    let mut v = HashMap::new();
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(s, &mut e) != 0;
        while ok {
            let n = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|&c| c == 0).unwrap_or(0)]);
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, e.th32ProcessID);
            if !h.is_null() {
                let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
                let (mut c, mut f, mut k, mut u) = (z, z, z, z);
                let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
                if GetProcessTimes(h, &mut c, &mut f, &mut k, &mut u) != 0 && GetProcessMemoryInfo(h, &mut m, std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32) != 0 {
                    let ft = |f: FILETIME| (((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64) as f64 / 1e7;
                    v.insert(e.th32ProcessID, (n, ft(k) + ft(u), m.WorkingSetSize as u64));
                }
                CloseHandle(h);
            }
            ok = Process32NextW(s, &mut e) != 0;
        }
        CloseHandle(s);
    }
    v
}

#[cfg(not(windows))]
fn processus() -> HashMap<u32, (String, f64, u64)> {
    let tic = 100.0; // _SC_CLK_TCK, presque toujours 100
    let page = 4096u64;
    let mut v = HashMap::new();
    for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else { continue };
        let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else { continue };
        // « pid (nom) état … » : le nom peut contenir des espaces
        let (Some(a), Some(b)) = (stat.find('('), stat.rfind(')')) else { continue };
        let nom = stat[a + 1..b].to_string();
        let ch: Vec<&str> = stat[b + 2..].split_whitespace().collect();
        let n = |i: usize| ch.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
        // après l'état : utime = 12e champ, stime = 13e, rss = 22e (en pages)
        let cpu = (n(11) + n(12)) / tic;
        let rss = n(21) as u64 * page;
        if rss > 0 {
            v.insert(pid, (nom, cpu, rss));
        }
    }
    v
}

/// Processus dont une fenêtre visible ne répond plus.
#[cfg(windows)]
fn geles() -> Vec<u32> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsHungAppWindow, IsWindowVisible};
    unsafe extern "system" fn rappel(h: HWND, l: LPARAM) -> BOOL {
        let v = &mut *(l as *mut Vec<u32>);
        if IsWindowVisible(h) != 0 && IsHungAppWindow(h) != 0 {
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, &mut pid);
            v.push(pid);
        }
        1
    }
    let mut v = vec![];
    unsafe { EnumWindows(Some(rappel), &mut v as *mut _ as LPARAM) };
    v
}

#[cfg(not(windows))]
fn geles() -> Vec<u32> {
    vec![]
}

/// Plantages récents (7 jours) par appli, d'après les rapports du système.
fn plantages() -> HashMap<String, u32> {
    let mut v = HashMap::new();
    let recent = |p: &std::path::Path| p.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d < Duration::from_secs(7 * 86_400));
    #[cfg(windows)]
    {
        let pd = std::env::var("ProgramData").unwrap_or(r"C:\ProgramData".into());
        let la = std::env::var("LOCALAPPDATA").unwrap_or_default();
        for d in [format!(r"{pd}\Microsoft\Windows\WER\ReportArchive"), format!(r"{pd}\Microsoft\Windows\WER\ReportQueue"), format!(r"{la}\Microsoft\Windows\WER\ReportArchive")] {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                // « AppCrash_chrome.exe_1a2b… » ou « AppHang_… »
                let n = e.file_name().to_string_lossy().into_owned();
                if let Some(r) = n.strip_prefix("AppCrash_") {
                    if recent(&e.path()) {
                        let app = r.split('_').next().unwrap_or(r).to_string();
                        *v.entry(app).or_insert(0) += 1;
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    for e in std::fs::read_dir("/var/crash").into_iter().flatten().flatten() {
        // « _usr_bin_firefox.1000.crash »
        let n = e.file_name().to_string_lossy().into_owned();
        if n.ends_with(".crash") && recent(&e.path()) {
            let app = n.split('.').next().unwrap_or("").rsplit('_').next().unwrap_or("").to_string();
            if !app.is_empty() {
                *v.entry(app).or_insert(0) += 1;
            }
        }
    }
    v
}

/// Nom affiché : « chrome.exe » → « chrome ».
fn joli(n: &str) -> String {
    n.strip_suffix(".exe").or(n.strip_suffix(".EXE")).unwrap_or(n).to_string()
}

/// Applis du système qu'on ne met pas au mur (elles ne sont pas « à toi »).
fn ignorer(n: &str) -> bool {
    let n = n.to_lowercase();
    ["system", "idle", "registry", "memory compression", "secure system", "kthreadd", "systemd", "kworker"].iter().any(|x| n == *x || n.starts_with("kworker"))
}

const INTERVALLE: u64 = 15;

fn duree(s: u64) -> String {
    match s {
        0..=59 => format!("{s} s"),
        60..=3599 => format!("{} min", s / 60),
        _ => format!("{} h {:02}", s / 3600, s % 3600 / 60),
    }
}

fn suivre(etat: Arc<Mutex<Semaine>>) {
    let coeurs = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4) as f64;
    let mut avant: HashMap<u32, (String, f64, u64)> = HashMap::new();
    let mut sauve = Instant::now();
    loop {
        let maint = processus();
        let gel = geles();
        {
            let mut s = etat.lock().unwrap();
            let n = semaine_actuelle();
            if s.numero != n {
                let podium = podium(&s.apps).into_iter().map(|(m, a, _)| (m.to_string(), a)).collect();
                *s = Semaine { numero: n, avant: if s.numero == 0 { vec![] } else { podium }, ..Default::default() };
            }
            s.releves += 1;
            // regroupe par appli (un navigateur a des dizaines de processus)
            let mut par_app: HashMap<String, (f64, u64, bool)> = HashMap::new();
            for (pid, (nom, cpu, ram)) in &maint {
                if ignorer(nom) {
                    continue;
                }
                let d = avant.get(pid).filter(|a| a.0 == *nom).map(|a| (cpu - a.1).max(0.0)).unwrap_or(0.0);
                let e = par_app.entry(joli(nom)).or_default();
                e.0 += d;
                e.1 += ram;
                e.2 |= gel.contains(pid);
            }
            for (app, (cpu, ram, g)) in par_app {
                let note = s.apps.entry(app).or_default();
                note.cpu_s += cpu;
                note.ram_max = note.ram_max.max(ram / 1_048_576);
                if !avant.is_empty() && cpu / INTERVALLE as f64 / coeurs > 0.25 {
                    note.chauffe += 1;
                }
                if g {
                    note.gele += 1;
                }
            }
            if s.releves % 20 == 1 {
                for (app, k) in plantages() {
                    s.apps.entry(joli(&app)).or_default().plantages = k;
                }
            }
            if sauve.elapsed() > Duration::from_secs(120) {
                enregistrer("mur_honte", &*s);
                sauve = Instant::now();
            }
        }
        avant = maint;
        std::thread::sleep(Duration::from_secs(INTERVALLE));
    }
}

/// (médaille, appli, explication) des pires de la semaine.
fn podium(apps: &BTreeMap<String, Note>) -> Vec<(&'static str, String, String)> {
    let mut v = vec![];
    let pire = |f: &dyn Fn(&Note) -> f64| apps.iter().filter(|(_, n)| f(n) > 0.0).max_by(|a, b| f(a.1).total_cmp(&f(b.1))).map(|(a, n)| (a.clone(), f(n)));
    if let Some((a, x)) = pire(&|n| n.ram_max as f64) {
        v.push(("🐷 Goinfre de mémoire", a, format!("jusqu'à {:.1} Go de RAM", x / 1024.0)));
    }
    if let Some((a, x)) = pire(&|n| n.cpu_s) {
        v.push(("🔥 Radiateur de la semaine", a, format!("{} de processeur", duree(x as u64))));
    }
    if let Some((a, x)) = pire(&|n| n.chauffe as f64) {
        v.push(("🥵 Fait souffler les ventilos", a, format!("{x:.0} fois au-dessus d'un quart du processeur")));
    }
    if let Some((a, x)) = pire(&|n| n.gele as f64) {
        v.push(("🧊 Statue de glace", a, format!("ne répondait plus pendant environ {}", duree(x as u64 * INTERVALLE))));
    }
    if let Some((a, x)) = pire(&|n| n.plantages as f64) {
        v.push(("💥 Reine du plantage", a, format!("{x:.0} plantage(s) en 7 jours")));
    }
    v
}

pub struct MurHonte {
    etat: Arc<Mutex<Semaine>>,
    tri: u8,
}

impl MurHonte {
    pub fn new() -> Self {
        let etat = Arc::new(Mutex::new(charger::<Semaine>("mur_honte")));
        let e = etat.clone();
        std::thread::Builder::new().name("mur_honte".into()).spawn(move || suivre(e)).ok();
        MurHonte { etat, tri: 0 }
    }
}

impl Outil for MurHonte {
    fn nom(&self) -> &'static str {
        "🏆 Mur de la honte des applis"
    }
    fn cat(&self) -> Cat {
        Cat::Systeme
    }
    fn resume(&self) -> Option<String> {
        let s = self.etat.lock().unwrap();
        podium(&s.apps).first().map(|(m, a, _)| format!("{m} : {a}"))
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let s = self.etat.lock().unwrap().clone();
        ui.heading("Mur de la honte des applis");
        ui.label(format!("Cette semaine (depuis lundi) · {} relevés, un toutes les {INTERVALLE} s quand Outils est ouvert.", s.releves));
        ui.add_space(6.0);
        let p = podium(&s.apps);
        if p.is_empty() {
            ui.weak("Pas encore assez de relevés. Reviens dans quelques minutes !");
        }
        let large = ui.available_width() > 520.0;
        ui.horizontal_wrapped(|ui| {
            for (m, a, d) in &p {
                egui::Frame::group(ui.style()).fill(Color32::from_rgb(60, 30, 40)).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(if large { 220.0 } else { ui.available_width() - 24.0 });
                    ui.label(RichText::new(*m).size(15.0).color(Color32::from_rgb(255, 200, 90)));
                    ui.label(RichText::new(a).size(22.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new(d).color(Color32::LIGHT_GRAY));
                });
            }
        });
        if !s.avant.is_empty() {
            ui.add_space(4.0);
            ui.weak(format!("La semaine dernière : {}", s.avant.iter().map(|(m, a)| format!("{} {a}", m.split(' ').next().unwrap_or(""))).collect::<Vec<_>>().join(" · ")));
        }
        ui.add_space(8.0);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong("Classement complet, trié par");
            for (k, t) in ["RAM", "Processeur", "Gels", "Plantages"].iter().enumerate() {
                if ui.selectable_label(self.tri == k as u8, *t).clicked() {
                    self.tri = k as u8;
                }
            }
        });
        let mut l: Vec<(&String, &Note)> = s.apps.iter().collect();
        let cle = |n: &Note| match self.tri {
            0 => n.ram_max as f64,
            1 => n.cpu_s,
            2 => n.gele as f64,
            _ => n.plantages as f64,
        };
        l.sort_by(|a, b| cle(b.1).total_cmp(&cle(a.1)));
        egui::ScrollArea::vertical().max_height(ui.available_height() - 10.0).show(ui, |ui| {
            egui::Grid::new("honte").striped(true).num_columns(5).show(ui, |ui| {
                for t in ["Appli", "RAM max", "Processeur", "Gels", "Plantages"] {
                    ui.strong(t);
                }
                ui.end_row();
                for (a, n) in l.iter().take(40) {
                    ui.label(a.as_str());
                    ui.label(format!("{} Mo", n.ram_max));
                    ui.label(duree(n.cpu_s as u64));
                    ui.label(if n.gele > 0 { format!("🧊 {}", n.gele) } else { "—".into() });
                    ui.label(if n.plantages > 0 { format!("💥 {}", n.plantages) } else { "—".into() });
                    ui.end_row();
                }
            });
        });
    }
}
