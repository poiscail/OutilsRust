//! Réseau de la maison (Windows) : discussion entre PC sans internet (696), partage d'écran entre PC (697),
//! ping graphique, site en panne ?, certificat d'un site (699, 700, 701), serveurs maison : musique, photos,
//! impression depuis le téléphone et messages secrets (725, 726, 727, 704), « pourquoi internet est lent »
//! et qualité du Wi-Fi heure par heure (728, 729).
use crate::outil::{base, charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SANS_FENETRE: u32 = 0x0800_0000;

fn commande(prog: &str, args: &[&str]) -> String {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(prog).args(args).creation_flags(SANS_FENETRE).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

fn maintenant() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn ip() -> String {
    crate::telephone::ip_locale().unwrap_or_else(|| "127.0.0.1".into())
}

fn qr_texture(ctx: &egui::Context, nom: &str, texte: &str) -> Option<egui::TextureHandle> {
    let img = crate::creatif_plus::image_qr(texte, 6, [20, 20, 20], [255, 255, 255], None)?;
    Some(ctx.load_texture(nom, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::NEAREST))
}

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

// ---------------------------------------------------------------------------------------------------
// Petit serveur web
// ---------------------------------------------------------------------------------------------------

pub struct Req {
    pub methode: String,
    pub chemin: String,
    pub params: Vec<(String, String)>,
    pub longueur: u64,
    pub plage: Option<(u64, Option<u64>)>,
}

impl Req {
    fn param(&self, k: &str) -> &str {
        self.params.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str()).unwrap_or("")
    }
}

fn lire_req(r: &mut impl BufRead) -> Option<Req> {
    let mut l = String::new();
    r.read_line(&mut l).ok()?;
    let mut p = l.split_whitespace();
    let methode = p.next()?.to_string();
    let cible = p.next()?.to_string();
    let (chemin, q) = cible.split_once('?').unwrap_or((&cible, ""));
    let params = q.split('&').filter(|x| !x.is_empty()).map(|x| {
        let (a, b) = x.split_once('=').unwrap_or((x, ""));
        (crate::telephone::decoder_url(a), crate::telephone::decoder_url(b))
    }).collect();
    let (mut longueur, mut plage) = (0, None);
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).ok()? == 0 || h.trim().is_empty() {
            break;
        }
        let Some((k, v)) = h.split_once(':') else { continue };
        match k.trim().to_ascii_lowercase().as_str() {
            "content-length" => longueur = v.trim().parse().unwrap_or(0),
            "range" => {
                if let Some((a, b)) = v.trim().strip_prefix("bytes=").and_then(|x| x.split_once('-')) {
                    if let Ok(a) = a.parse() {
                        plage = Some((a, b.parse().ok()));
                    }
                }
            }
            _ => {}
        }
    }
    Some(Req { methode, chemin: crate::telephone::decoder_url(chemin), params, longueur, plage })
}

fn repondre(s: &mut TcpStream, code: &str, type_: &str, corps: &[u8]) {
    let _ = write!(s, "HTTP/1.1 {code}\r\nContent-Type: {type_}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n", corps.len());
    let _ = s.write_all(corps);
}

fn page(titre: &str, corps: &str) -> Vec<u8> {
    format!(r#"<!doctype html><html lang=fr><head><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><title>{t}</title>
<style>body{{margin:0;font-family:system-ui,sans-serif;background:#10141c;color:#e8eef8;padding:16px}}a{{color:#8cc4ff}}.b{{display:block;padding:14px;margin:8px 0;border-radius:12px;background:#1b2230;color:#e8eef8;text-decoration:none;font-size:18px}}
.g{{display:grid;grid-template-columns:repeat(auto-fill,minmax(110px,1fr));gap:6px}}.g img{{width:100%;aspect-ratio:1;object-fit:cover;border-radius:8px}}li{{padding:10px;border-bottom:1px solid #263042;cursor:pointer}}li.on{{color:#ffd27a}}audio{{width:100%}}
button{{font-size:18px;padding:12px 18px;border-radius:10px;border:0;background:#3b82f6;color:#fff}}</style></head><body><h2>{t}</h2>{corps}</body></html>"#, t = echapper(titre)).into_bytes()
}

fn type_de(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref() {
        Some("mp3") => "audio/mpeg",
        Some("m4a" | "aac") => "audio/mp4",
        Some("ogg" | "opus") => "audio/ogg",
        Some("flac") => "audio/flac",
        Some("wav") => "audio/wav",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("mp4") => "video/mp4",
        _ => "application/octet-stream",
    }
}

/// Envoie un fichier, morceau demandé compris (pour avancer dans une chanson).
fn envoyer_fichier(s: &mut TcpStream, p: &Path, plage: Option<(u64, Option<u64>)>) {
    let Ok(mut f) = std::fs::File::open(p) else {
        repondre(s, "404 Not Found", "text/plain", b"introuvable");
        return;
    };
    let total = f.metadata().map(|m| m.len()).unwrap_or(0);
    let (debut, fin) = match plage {
        Some((a, b)) if a < total => (a, b.unwrap_or(total - 1).min(total - 1)),
        _ => (0, total.saturating_sub(1)),
    };
    let n = if total == 0 { 0 } else { fin - debut + 1 };
    let entete = if plage.is_some() && total > 0 {
        format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {debut}-{fin}/{total}\r\n")
    } else {
        "HTTP/1.1 200 OK\r\n".to_string()
    };
    let _ = write!(s, "{entete}Content-Type: {}\r\nContent-Length: {n}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n", type_de(p));
    use std::io::Seek;
    let _ = f.seek(std::io::SeekFrom::Start(debut));
    let _ = std::io::copy(&mut f.take(n), s);
}

fn lister(d: &Path, exts: &[&str], max: usize) -> Vec<PathBuf> {
    let mut v = vec![];
    let mut pile = vec![d.to_path_buf()];
    while let Some(x) = pile.pop() {
        for e in std::fs::read_dir(&x).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if p.is_dir() {
                pile.push(p);
            } else if p.extension().and_then(|e| e.to_str()).is_some_and(|e| exts.contains(&e.to_lowercase().as_str())) {
                v.push(p);
                if v.len() >= max {
                    return v;
                }
            }
        }
    }
    v
}

// ===================================================================================================
// 💬 Discussion entre PC (696)
// ===================================================================================================

const PORT_DISCUSSION: u16 = 47615;

pub struct Discussion {
    pseudo: String,
    moi: u64,
    messages: Arc<Mutex<Vec<(String, String, String, bool)>>>,
    presents: Arc<Mutex<HashMap<String, Instant>>>,
    saisie: String,
    erreur: Arc<Mutex<String>>,
}

fn envoyer_udp(v: &serde_json::Value) {
    if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
        let _ = s.set_broadcast(true);
        let b = v.to_string();
        let _ = s.send_to(b.as_bytes(), ("255.255.255.255", PORT_DISCUSSION));
        if let Some(ip) = crate::telephone::ip_locale() {
            if let Some((a, _)) = ip.rsplit_once('.') {
                let _ = s.send_to(b.as_bytes(), (format!("{a}.255").as_str(), PORT_DISCUSSION));
            }
        }
    }
}

fn heure() -> String {
    let t = crate::pressepapiers::maintenant_utc() + crate::pressepapiers::decalage();
    format!("{:02}:{:02}", (t / 3600).rem_euclid(24), (t / 60).rem_euclid(60))
}

impl Discussion {
    pub fn new() -> Self {
        let mut pseudo: String = charger("discussion_pseudo");
        if pseudo.is_empty() {
            pseudo = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into());
        }
        let moi = crate::outil::hasard(u64::MAX);
        let d = Discussion { pseudo, moi, messages: Arc::default(), presents: Arc::default(), saisie: String::new(), erreur: Arc::default() };
        let (ms, pr, er) = (d.messages.clone(), d.presents.clone(), d.erreur.clone());
        std::thread::spawn(move || {
            let s = match UdpSocket::bind(("0.0.0.0", PORT_DISCUSSION)) {
                Ok(s) => s,
                Err(e) => {
                    *er.lock().unwrap() = format!("Impossible d'écouter le réseau : {e}");
                    return;
                }
            };
            let mut b = [0u8; 8192];
            while let Ok((n, _)) = s.recv_from(&mut b) {
                let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b[..n]) else { continue };
                if v["id"].as_u64() == Some(moi) {
                    continue;
                }
                let de = v["n"].as_str().unwrap_or("?").chars().take(30).collect::<String>();
                pr.lock().unwrap().insert(de.clone(), Instant::now());
                if let Some(t) = v["t"].as_str() {
                    let t: String = t.chars().take(2000).collect();
                    crate::systeme::notifier(&format!("💬 {de}"), &t);
                    ms.lock().unwrap().push((heure(), de, t, false));
                }
            }
        });
        let (p, id) = (d.pseudo.clone(), moi);
        let pseudo = Arc::new(Mutex::new(p));
        let ps = pseudo.clone();
        std::thread::spawn(move || loop {
            envoyer_udp(&serde_json::json!({"id": id, "n": *ps.lock().unwrap()}));
            std::thread::sleep(Duration::from_secs(20));
        });
        d
    }
}

impl Outil for Discussion {
    fn nom(&self) -> &'static str {
        "💬 Discussion entre PC"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Discussion entre les PC de la maison");
        ui.weak("Pour se parler d'une pièce à l'autre sans internet : les messages passent seulement par ta box ou ton Wi-Fi. Il faut qu'Outils soit ouvert sur l'autre PC, avec cet outil ouvert au moins une fois.");
        let e = self.erreur.lock().unwrap().clone();
        if !e.is_empty() {
            ui.colored_label(Color32::LIGHT_RED, e);
        }
        ui.horizontal(|ui| {
            ui.label("Ton nom :");
            if ui.text_edit_singleline(&mut self.pseudo).lost_focus() {
                enregistrer("discussion_pseudo", &self.pseudo);
            }
        });
        let presents: Vec<String> = self.presents.lock().unwrap().iter().filter(|(_, t)| t.elapsed() < Duration::from_secs(70)).map(|(n, _)| n.clone()).collect();
        ui.label(if presents.is_empty() { "Personne d'autre pour l'instant.".to_string() } else { format!("🟢 En ligne : {}", presents.join(", ")) });
        ui.separator();
        let h = (ui.available_height() - 70.0).max(150.0);
        egui::ScrollArea::vertical().max_height(h).stick_to_bottom(true).show(ui, |ui| {
            for (t, de, m, moi) in self.messages.lock().unwrap().iter() {
                ui.with_layout(egui::Layout::top_down(if *moi { egui::Align::Max } else { egui::Align::Min }), |ui| {
                    egui::Frame::new().fill(if *moi { Color32::from_rgb(40, 80, 130) } else { Color32::from_rgb(48, 48, 56) }).corner_radius(10.0).inner_margin(8.0).show(ui, |ui| {
                        ui.set_max_width(ui.available_width() * 0.8);
                        ui.label(RichText::new(format!("{de} · {t}")).small().weak());
                        ui.label(m);
                    });
                });
            }
        });
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut self.saisie).desired_width(ui.available_width() - 90.0).hint_text("Ton message…"));
            let entree = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("➤ Envoyer").clicked() || entree) && !self.saisie.trim().is_empty() {
                let t = std::mem::take(&mut self.saisie);
                envoyer_udp(&serde_json::json!({"id": self.moi, "n": self.pseudo, "t": t}));
                self.messages.lock().unwrap().push((heure(), self.pseudo.clone(), t, true));
                r.request_focus();
            }
        });
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }
}

// ===================================================================================================
// 🖥 Partage d'écran entre PC (697)
// ===================================================================================================

const PORT_ECRAN: u16 = 8099;

/// Image JPEG de tout l'écran, réduite à 1600 pixels de large au plus.
fn capture_jpeg() -> Option<Vec<u8>> {
    let e = crate::capture::win::capturer()?;
    let mut rgb = image::RgbImage::new(e.w as u32, e.h as u32);
    for (i, p) in rgb.pixels_mut().enumerate() {
        let o = i * 4;
        *p = image::Rgb([e.bgra[o + 2], e.bgra[o + 1], e.bgra[o]]);
    }
    let rgb = if e.w > 1600 { image::imageops::resize(&rgb, 1600, (e.h as u32 * 1600 / e.w as u32).max(1), image::imageops::FilterType::Triangle) } else { rgb };
    let mut out = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 65).encode_image(&rgb).ok()?;
    Some(out)
}

pub struct PartageEcran {
    cle: String,
    marche: Arc<AtomicBool>,
    spectateurs: Arc<Mutex<HashMap<String, Instant>>>,
    erreur: Arc<Mutex<String>>,
    qr: Option<egui::TextureHandle>,
    adresse: String,
    image: Arc<Mutex<Option<(Instant, image::RgbaImage)>>>,
    vu: Arc<Mutex<Instant>>,
    regarde: Arc<AtomicBool>,
    tex: Option<egui::TextureHandle>,
    message: Arc<Mutex<String>>,
}

impl PartageEcran {
    pub fn new() -> Self {
        PartageEcran {
            cle: crate::telephone::nouvelle_cle(),
            marche: Arc::default(),
            spectateurs: Arc::default(),
            erreur: Arc::default(),
            qr: None,
            adresse: charger("ecran_distant"),
            image: Arc::default(),
            vu: Arc::new(Mutex::new(Instant::now())),
            regarde: Arc::default(),
            tex: None,
            message: Arc::default(),
        }
    }

    fn demarrer(&self) {
        if self.marche.swap(true, Relaxed) {
            return;
        }
        let (cle, marche, sp, er) = (self.cle.clone(), self.marche.clone(), self.spectateurs.clone(), self.erreur.clone());
        std::thread::spawn(move || {
            let l = match TcpListener::bind(("0.0.0.0", PORT_ECRAN)) {
                Ok(l) => l,
                Err(e) => {
                    *er.lock().unwrap() = format!("Port {PORT_ECRAN} occupé : {e}");
                    marche.store(false, Relaxed);
                    return;
                }
            };
            let _ = l.set_nonblocking(true);
            let cache: Arc<Mutex<(Instant, Vec<u8>)>> = Arc::new(Mutex::new((Instant::now() - Duration::from_secs(5), vec![])));
            while marche.load(Relaxed) {
                let Ok((s, adr)) = l.accept() else {
                    std::thread::sleep(Duration::from_millis(30));
                    continue;
                };
                let (cle, sp, cache) = (cle.clone(), sp.clone(), cache.clone());
                std::thread::spawn(move || {
                    let _ = s.set_nonblocking(false);
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut s2 = s;
                    let Ok(c) = s2.try_clone() else { return };
                    let Some(r) = lire_req(&mut BufReader::new(c)) else { return };
                    if r.param("k") != cle {
                        repondre(&mut s2, "403 Forbidden", "text/plain; charset=utf-8", "Lien incomplet : recopie-le en entier.".as_bytes());
                        return;
                    }
                    if r.chemin == "/ecran.jpg" {
                        sp.lock().unwrap().insert(adr.ip().to_string(), Instant::now());
                        let jpg = {
                            let mut c = cache.lock().unwrap();
                            if c.0.elapsed() > Duration::from_millis(120) {
                                if let Some(j) = capture_jpeg() {
                                    *c = (Instant::now(), j);
                                }
                            }
                            c.1.clone()
                        };
                        repondre(&mut s2, "200 OK", "image/jpeg", &jpg);
                    } else {
                        let js = format!("<img id=i style='width:100%'><script>async function f(){{try{{const r=await fetch('/ecran.jpg?k={cle}&t='+Date.now());const b=await r.blob();const u=URL.createObjectURL(b);const v=i.src;i.src=u;if(v)URL.revokeObjectURL(v)}}catch(e){{}}setTimeout(f,150)}}f()</script>");
                        repondre(&mut s2, "200 OK", "text/html; charset=utf-8", &page("Écran partagé", &js));
                    }
                });
            }
        });
    }

    fn regarder(&self) {
        *self.vu.lock().unwrap() = Instant::now();
        if self.regarde.swap(true, Relaxed) {
            return;
        }
        let (adr, img, vu, rg, msg) = (self.adresse.trim().to_string(), self.image.clone(), self.vu.clone(), self.regarde.clone(), self.message.clone());
        std::thread::spawn(move || {
            let (base_url, cle) = match adr.split_once("?k=") {
                Some((a, k)) => (a.trim_end_matches('/').to_string(), k.to_string()),
                None => (adr.trim_end_matches('/').to_string(), String::new()),
            };
            let base_url = if base_url.starts_with("http") { base_url } else { format!("http://{base_url}") };
            let ag = ureq::AgentBuilder::new().timeout(Duration::from_secs(5)).build();
            while vu.lock().unwrap().elapsed() < Duration::from_secs(2) {
                match ag.get(&format!("{base_url}/ecran.jpg")).query("k", &cle).call() {
                    Ok(r) => {
                        let mut b = vec![];
                        let _ = r.into_reader().take(20_000_000).read_to_end(&mut b);
                        if let Ok(i) = image::load_from_memory(&b) {
                            *img.lock().unwrap() = Some((Instant::now(), i.to_rgba8()));
                            msg.lock().unwrap().clear();
                        }
                    }
                    Err(e) => {
                        *msg.lock().unwrap() = format!("Pas de réponse : {e}");
                        std::thread::sleep(Duration::from_secs(1));
                    }
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            rg.store(false, Relaxed);
        });
    }
}

impl Outil for PartageEcran {
    fn nom(&self) -> &'static str {
        "🖥 Partage d'écran entre PC"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Partage d'écran entre PC");
        ui.weak("Montre ton écran à un autre PC ou à un téléphone de la maison (même box), sans compte et sans internet.");
        ui.columns(2, |c| {
            let ui = &mut c[0];
            ui.label(RichText::new("📤 Montrer mon écran").strong());
            let marche = self.marche.load(Relaxed);
            if !marche {
                if ui.button("▶ Partager mon écran").clicked() {
                    self.erreur.lock().unwrap().clear();
                    self.demarrer();
                }
            } else {
                if ui.button("⏹ Arrêter le partage").clicked() {
                    self.marche.store(false, Relaxed);
                    self.cle = crate::telephone::nouvelle_cle();
                    self.qr = None;
                }
                let lien = format!("http://{}:{PORT_ECRAN}/?k={}", ip(), self.cle);
                ui.label("Sur l'autre appareil, ouvre ce lien (ou colle-le dans cet outil) :");
                ui.horizontal(|ui| {
                    ui.monospace(&lien);
                    if ui.small_button("📋").clicked() {
                        ui.ctx().copy_text(lien.clone());
                    }
                });
                if self.qr.is_none() {
                    self.qr = qr_texture(ui.ctx(), "qr_ecran", &lien);
                }
                if let Some(t) = &self.qr {
                    ui.image(egui::load::SizedTexture::new(t.id(), Vec2::splat(150.0)));
                }
                let n = self.spectateurs.lock().unwrap().values().filter(|t| t.elapsed() < Duration::from_secs(3)).count();
                ui.label(if n == 0 { "Personne ne regarde.".to_string() } else { format!("👀 {n} appareil(s) regardent ton écran.") });
            }
            let e = self.erreur.lock().unwrap().clone();
            if !e.is_empty() {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
            let ui = &mut c[1];
            ui.label(RichText::new("📥 Regarder un autre PC").strong());
            ui.horizontal(|ui| {
                if ui.add(egui::TextEdit::singleline(&mut self.adresse).hint_text("http://192.168.1.20:8099/?k=…")).lost_focus() {
                    enregistrer("ecran_distant", &self.adresse);
                }
            });
            if !self.adresse.trim().is_empty() {
                self.regarder();
            }
            let m = self.message.lock().unwrap().clone();
            if !m.is_empty() {
                ui.colored_label(Color32::from_rgb(230, 160, 60), m);
            }
        });
        if let Some((t, img)) = self.image.lock().unwrap().take() {
            let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            match &mut self.tex {
                Some(x) => x.set(ci, egui::TextureOptions::LINEAR),
                None => self.tex = Some(ui.ctx().load_texture("ecran_distant", ci, egui::TextureOptions::LINEAR)),
            }
            let _ = t;
        }
        if let (Some(t), false) = (&self.tex, self.adresse.trim().is_empty()) {
            let s = t.size_vec2();
            let l = ui.available_width();
            let h = (l * s.y / s.x).min(ui.available_height());
            ui.image(egui::load::SizedTexture::new(t.id(), Vec2::new(h * s.x / s.y, h)));
        }
        ui.ctx().request_repaint_after(Duration::from_millis(120));
    }
}

// ===================================================================================================
// 🌐 Sites : ping, panne, certificat (699, 700, 701)
// ===================================================================================================

/// Jours depuis le 1/1/1970 d'une date (algorithme de H. Hinnant).
pub fn jours(a: i64, m: i64, j: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let ere = a.div_euclid(400);
    let ae = a - ere * 400;
    let jda = (153 * ((m + 9) % 12) + 2) / 5 + j - 1;
    let jde = ae * 365 + ae / 4 - ae / 100 + jda;
    ere * 146097 + jde - 719468
}

fn tlv(b: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let t = *b.first()?;
    let l0 = *b.get(1)? as usize;
    let (l, d) = if l0 < 0x80 {
        (l0, 2)
    } else {
        let n = l0 & 0x7f;
        if n == 0 || n > 4 {
            return None;
        }
        (b.get(2..2 + n)?.iter().fold(0usize, |a, x| a << 8 | *x as usize), 2 + n)
    };
    Some((t, b.get(d..d + l)?, b.get(d + l..)?))
}

fn nom_x509(mut b: &[u8]) -> (String, String) {
    let (mut cn, mut o) = (String::new(), String::new());
    while let Some((_, set, reste)) = tlv(b) {
        b = reste;
        if let Some((_, seq, _)) = tlv(set) {
            if let Some((_, oid, r)) = tlv(seq) {
                if let Some((_, v, _)) = tlv(r) {
                    let v = String::from_utf8_lossy(v).into_owned();
                    match oid {
                        [0x55, 0x04, 0x03] => cn = v,
                        [0x55, 0x04, 0x0a] => o = v,
                        _ => {}
                    }
                }
            }
        }
    }
    (cn, o)
}

fn date_x509(t: u8, v: &[u8]) -> Option<(i64, i64, i64)> {
    let s = std::str::from_utf8(v).ok()?;
    let (a, r) = if t == 0x17 {
        let a: i64 = s.get(0..2)?.parse().ok()?;
        (if a < 50 { 2000 + a } else { 1900 + a }, s.get(2..)?)
    } else {
        (s.get(0..4)?.parse().ok()?, s.get(4..)?)
    };
    Some((a, r.get(0..2)?.parse().ok()?, r.get(2..4)?.parse().ok()?))
}

#[derive(Debug, Default, Clone)]
pub struct InfosCertificat {
    pub pour: String,
    pub emetteur: String,
    pub debut: (i64, i64, i64),
    pub fin: (i64, i64, i64),
    pub noms: Vec<String>,
}

/// Lecture minimale d'un certificat X.509 (DER).
pub fn lire_certificat(der: &[u8]) -> Option<InfosCertificat> {
    let (_, cert, _) = tlv(der)?;
    let (_, tbs, _) = tlv(cert)?;
    let mut b = tbs;
    let (t, _, r) = tlv(b)?;
    if t == 0xa0 {
        b = r;
    }
    let (_, _, b) = tlv(b)?; // numéro de série
    let (_, _, b) = tlv(b)?; // algorithme
    let (_, emetteur, b) = tlv(b)?;
    let (_, validite, b) = tlv(b)?;
    let (_, sujet, mut b) = tlv(b)?;
    let (t1, d1, r) = tlv(validite)?;
    let (t2, d2, _) = tlv(r)?;
    let mut info = InfosCertificat { debut: date_x509(t1, d1)?, fin: date_x509(t2, d2)?, ..Default::default() };
    let (cn, o) = nom_x509(sujet);
    info.pour = if cn.is_empty() { o } else { cn };
    let (cn, o) = nom_x509(emetteur);
    info.emetteur = if o.is_empty() { cn } else if cn.is_empty() { o } else { format!("{o} ({cn})") };
    // extensions : [3] après la clé publique
    while let Some((t, v, r)) = tlv(b) {
        b = r;
        if t != 0xa3 {
            continue;
        }
        let Some((_, mut exts, _)) = tlv(v) else { break };
        while let Some((_, ext, r)) = tlv(exts) {
            exts = r;
            let Some((_, oid, mut r)) = tlv(ext) else { continue };
            if oid != [0x55, 0x1d, 0x11] {
                continue;
            }
            if let Some((0x01, _, r2)) = tlv(r) {
                r = r2;
            }
            if let Some((_, oct, _)) = tlv(r) {
                if let Some((_, mut gn, _)) = tlv(oct) {
                    while let Some((t, v, r)) = tlv(gn) {
                        gn = r;
                        if t == 0x82 {
                            info.noms.push(String::from_utf8_lossy(v).into_owned());
                        }
                    }
                }
            }
        }
    }
    Some(info)
}

fn temps_tcp(hote: &str, port: u16) -> Option<f32> {
    let a = (hote, port).to_socket_addrs().ok()?.next()?;
    let t = Instant::now();
    TcpStream::connect_timeout(&a, Duration::from_secs(2)).ok()?;
    Some(t.elapsed().as_secs_f32() * 1000.0)
}

fn verifier_certificat(hote: &str) -> Result<(InfosCertificat, String, String), String> {
    let a = (hote, 443).to_socket_addrs().map_err(|e| format!("Site introuvable : {e}"))?.next().ok_or("Site introuvable")?;
    let connecter = |accepte_tout: bool| -> Result<native_tls::TlsStream<TcpStream>, String> {
        let s = TcpStream::connect_timeout(&a, Duration::from_secs(5)).map_err(|e| format!("Connexion impossible : {e}"))?;
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let c = native_tls::TlsConnector::builder().danger_accept_invalid_certs(accepte_tout).danger_accept_invalid_hostnames(accepte_tout).build().map_err(|e| e.to_string())?;
        c.connect(hote, s).map_err(|e| e.to_string())
    };
    let (flux, avis) = match connecter(false) {
        Ok(f) => (f, String::new()),
        Err(e) => (connecter(true)?, e),
    };
    let der = flux.peer_certificate().map_err(|e| e.to_string())?.ok_or("Pas de certificat")?.to_der().map_err(|e| e.to_string())?;
    use sha2::Digest;
    let empreinte = sha2::Sha256::digest(&der).iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":");
    Ok((lire_certificat(&der).ok_or("Certificat illisible")?, avis, empreinte))
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct ReglagesSites {
    hotes: Vec<String>,
}

impl Default for ReglagesSites {
    fn default() -> Self {
        ReglagesSites { hotes: vec!["google.fr".into(), "cloudflare.com".into(), "wikipedia.org".into(), "youtube.com".into()] }
    }
}

type Courbes = Arc<Mutex<Vec<(String, VecDeque<Option<f32>>)>>>;

pub struct Sites {
    onglet: usize,
    r: ReglagesSites,
    nouveau: String,
    courbes: Courbes,
    vu: Arc<Mutex<Instant>>,
    ping_actif: Arc<AtomicBool>,
    site: String,
    panne: Arc<Mutex<Option<Vec<(bool, String)>>>>,
    cert: Arc<Mutex<Option<Result<(InfosCertificat, String, String), String>>>>,
    hote_cert: String,
}

const COULEURS: [Color32; 6] = [Color32::from_rgb(90, 170, 255), Color32::from_rgb(255, 150, 70), Color32::from_rgb(110, 210, 120), Color32::from_rgb(230, 100, 200), Color32::from_rgb(240, 220, 90), Color32::from_rgb(160, 140, 255)];

impl Sites {
    pub fn new() -> Self {
        Sites { onglet: 0, r: charger("sites_ping"), nouveau: String::new(), courbes: Arc::default(), vu: Arc::new(Mutex::new(Instant::now())), ping_actif: Arc::default(), site: String::new(), panne: Arc::default(), cert: Arc::default(), hote_cert: String::new() }
    }

    fn pinguer(&self) {
        *self.vu.lock().unwrap() = Instant::now();
        {
            let mut c = self.courbes.lock().unwrap();
            c.retain(|(h, _)| self.r.hotes.contains(h));
            for h in &self.r.hotes {
                if !c.iter().any(|(x, _)| x == h) {
                    c.push((h.clone(), VecDeque::new()));
                }
            }
        }
        if self.ping_actif.swap(true, Relaxed) {
            return;
        }
        let (c, vu, actif) = (self.courbes.clone(), self.vu.clone(), self.ping_actif.clone());
        std::thread::spawn(move || {
            while vu.lock().unwrap().elapsed() < Duration::from_secs(3) {
                let hotes: Vec<String> = c.lock().unwrap().iter().map(|x| x.0.clone()).collect();
                let res: Vec<(String, Option<f32>)> = std::thread::scope(|s| {
                    let h: Vec<_> = hotes.iter().map(|h| s.spawn(move || (h.clone(), temps_tcp(h, 443)))).collect();
                    h.into_iter().filter_map(|x| x.join().ok()).collect()
                });
                for (h, ms) in res {
                    if let Some(x) = c.lock().unwrap().iter_mut().find(|x| x.0 == h) {
                        x.1.push_back(ms);
                        if x.1.len() > 90 {
                            x.1.pop_front();
                        }
                    }
                }
                std::thread::sleep(Duration::from_secs(2));
            }
            actif.store(false, Relaxed);
        });
    }

    fn ui_ping(&mut self, ui: &mut egui::Ui) {
        ui.label("Temps de réponse de plusieurs sites, toutes les 2 secondes. Une courbe qui saute ou des trous = connexion instable.");
        ui.horizontal_wrapped(|ui| {
            let mut enlever = None;
            for (i, h) in self.r.hotes.iter().enumerate() {
                if ui.button(RichText::new(format!("{h} ✖")).color(COULEURS[i % 6])).on_hover_text("Enlever").clicked() {
                    enlever = Some(i);
                }
            }
            if let Some(i) = enlever {
                self.r.hotes.remove(i);
                enregistrer("sites_ping", &self.r);
            }
            ui.add(egui::TextEdit::singleline(&mut self.nouveau).desired_width(140.0).hint_text("autre site"));
            if ui.button("➕").clicked() && !self.nouveau.trim().is_empty() && self.r.hotes.len() < 6 {
                self.r.hotes.push(crate::vie_privee::domaine(&self.nouveau));
                self.nouveau.clear();
                enregistrer("sites_ping", &self.r);
            }
        });
        self.pinguer();
        let c = self.courbes.lock().unwrap().clone();
        let max = c.iter().flat_map(|x| x.1.iter().flatten()).fold(50.0f32, |a, b| a.max(*b)) * 1.15;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 220.0), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 6.0, Color32::from_gray(22));
        for k in 1..4 {
            let y = rect.bottom() - rect.height() * k as f32 / 4.0;
            p.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], Stroke::new(1.0f32, Color32::from_gray(45)));
            p.text(egui::pos2(rect.left() + 4.0, y), egui::Align2::LEFT_BOTTOM, format!("{:.0} ms", max * k as f32 / 4.0), egui::FontId::proportional(11.0), Color32::GRAY);
        }
        for (i, (_, v)) in c.iter().enumerate() {
            let pts: Vec<Option<egui::Pos2>> = v.iter().enumerate().map(|(j, ms)| ms.map(|m| egui::pos2(rect.right() - (v.len() - 1 - j) as f32 * rect.width() / 89.0, rect.bottom() - m / max * rect.height()))).collect();
            for w in pts.windows(2) {
                if let [Some(a), Some(b)] = w {
                    p.line_segment([*a, *b], Stroke::new(2.0f32, COULEURS[i % 6]));
                }
            }
            for (j, x) in pts.iter().enumerate() {
                if x.is_none() {
                    let xx = rect.right() - (v.len() - 1 - j) as f32 * rect.width() / 89.0;
                    p.circle_filled(egui::pos2(xx, rect.top() + 8.0 + i as f32 * 6.0), 3.0, Color32::RED);
                }
            }
        }
        egui::Grid::new("ping_stats").striped(true).show(ui, |ui| {
            ui.label("");
            ui.label("dernier");
            ui.label("moyenne");
            ui.label("pertes");
            ui.end_row();
            for (i, (h, v)) in c.iter().enumerate() {
                let ok: Vec<f32> = v.iter().flatten().copied().collect();
                ui.colored_label(COULEURS[i % 6], h);
                ui.label(v.back().copied().flatten().map(|m| format!("{m:.0} ms")).unwrap_or("—".into()));
                ui.label(if ok.is_empty() { "—".into() } else { format!("{:.0} ms", ok.iter().sum::<f32>() / ok.len() as f32) });
                ui.label(if v.is_empty() { "—".into() } else { format!("{:.0} %", (v.len() - ok.len()) as f32 * 100.0 / v.len() as f32) });
                ui.end_row();
            }
        });
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }

    fn ui_panne(&mut self, ui: &mut egui::Ui) {
        ui.label("Un site ne marche pas ? Vérifie si c'est le site, ton internet, ou le « carnet d'adresses » (DNS) de ta box.");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.site).hint_text("exemple.fr"));
            let d = crate::vie_privee::domaine(&self.site);
            if ui.add_enabled(!d.is_empty(), egui::Button::new("🔍 Vérifier")).clicked() {
                *self.panne.lock().unwrap() = Some(vec![]);
                let res = self.panne.clone();
                std::thread::spawn(move || {
                    let dire = |ok: bool, t: String| {
                        if let Some(v) = res.lock().unwrap().as_mut() {
                            v.push((ok, t));
                        }
                    };
                    let ag = ureq::AgentBuilder::new().timeout(Duration::from_secs(10)).build();
                    let dns_local = (d.as_str(), 443).to_socket_addrs().map(|mut x| x.next()).ok().flatten();
                    let doh = ag.get("https://cloudflare-dns.com/dns-query").set("accept", "application/dns-json").query("name", &d).query("type", "A").call().ok().and_then(|r| r.into_json::<serde_json::Value>().ok()).and_then(|j| j["Answer"].as_array().and_then(|a| a.iter().rev().find_map(|x| x["data"].as_str().map(String::from))));
                    let internet = ag.get("https://www.google.com/generate_204").call().is_ok() || ag.get("https://cloudflare.com/cdn-cgi/trace").call().is_ok();
                    dire(internet, if internet { "Ton internet marche (Google et Cloudflare répondent).".into() } else { "Ton internet ne marche pas : ni Google ni Cloudflare ne répondent. Redémarre ta box.".into() });
                    match (&dns_local, &doh) {
                        (Some(a), _) => dire(true, format!("Ton PC trouve l'adresse du site ({}).", a.ip())),
                        (None, Some(x)) => dire(false, format!("Ta box ne trouve pas l'adresse du site, alors qu'elle existe ({x}) : le problème vient du DNS de ta box ou de ton fournisseur. Essaie l'outil « DNS » d'Outils.")),
                        (None, None) => dire(false, "Ce nom de site n'existe pas (ou plus). Vérifie l'orthographe.".into()),
                    }
                    let t = Instant::now();
                    match ag.get(&format!("https://{d}")).call() {
                        Ok(r) => dire(true, format!("✅ Le site répond (code {}) en {:.1} s. S'il ne marche pas chez toi, vide le cache du navigateur (Ctrl+F5).", r.status(), t.elapsed().as_secs_f32())),
                        Err(ureq::Error::Status(c, _)) if c < 500 => dire(true, format!("Le site répond (code {c}) : il marche, mais refuse peut-être les robots comme Outils.")),
                        Err(ureq::Error::Status(c, _)) => dire(false, format!("Le site répond mais il est en panne (erreur {c} de son côté). Ça vient de lui, pas de toi : réessaie plus tard.")),
                        Err(e) if internet => dire(false, format!("Le site ne répond pas alors que ton internet marche : il est sans doute en panne pour tout le monde. ({e})")),
                        Err(e) => dire(false, format!("Le site ne répond pas ({e}).")),
                    }
                    dire(true, "FIN".into());
                });
            }
        });
        let v = self.panne.lock().unwrap().clone();
        if let Some(v) = v {
            let fini = v.iter().any(|x| x.1 == "FIN");
            for (ok, t) in v.iter().filter(|x| x.1 != "FIN") {
                ui.label(format!("{} {t}", if *ok { "✅" } else { "❌" }));
            }
            if !fini {
                ui.spinner();
                ui.ctx().request_repaint_after(Duration::from_millis(200));
            } else {
                let d = crate::vie_privee::domaine(&self.site);
                ui.hyperlink_to("Voir ce qu'en disent les autres internautes", format!("https://downforeveryoneorjustme.com/{d}"));
            }
        }
    }

    fn ui_cert(&mut self, ui: &mut egui::Ui) {
        ui.label("Le cadenas 🔒 d'un site : qui l'a délivré, jusqu'à quand il est valable, et si Windows lui fait confiance.");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.hote_cert).hint_text("exemple.fr"));
            let d = crate::vie_privee::domaine(&self.hote_cert);
            if ui.add_enabled(!d.is_empty(), egui::Button::new("🔍 Vérifier")).clicked() {
                *self.cert.lock().unwrap() = None;
                let c = self.cert.clone();
                ui.ctx().memory_mut(|m| m.data.insert_temp(egui::Id::new("cert_en_cours"), true));
                std::thread::spawn(move || {
                    let r = verifier_certificat(&d);
                    *c.lock().unwrap() = Some(r);
                });
            }
        });
        let r = self.cert.lock().unwrap().clone();
        match r {
            None => {
                if ui.ctx().memory(|m| m.data.get_temp::<bool>(egui::Id::new("cert_en_cours")).unwrap_or(false)) {
                    ui.spinner();
                    ui.ctx().request_repaint_after(Duration::from_millis(200));
                }
            }
            Some(Err(e)) => {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
            Some(Ok((i, avis, empreinte))) => {
                let auj = jours_aujourdhui();
                let reste = jours(i.fin.0, i.fin.1, i.fin.2) - auj;
                if avis.is_empty() {
                    ui.colored_label(Color32::LIGHT_GREEN, "✅ Certificat valide : Windows fait confiance à ce site.");
                } else {
                    ui.colored_label(Color32::LIGHT_RED, format!("⚠ Windows refuse ce certificat : {avis}"));
                }
                egui::Grid::new("cert").num_columns(2).show(ui, |ui| {
                    ui.label("Pour");
                    ui.label(&i.pour);
                    ui.end_row();
                    ui.label("Délivré par");
                    ui.label(&i.emetteur);
                    ui.end_row();
                    ui.label("Valable du");
                    ui.label(format!("{:02}/{:02}/{} au {:02}/{:02}/{}", i.debut.2, i.debut.1, i.debut.0, i.fin.2, i.fin.1, i.fin.0));
                    ui.end_row();
                    ui.label("Reste");
                    if reste < 0 {
                        ui.colored_label(Color32::LIGHT_RED, format!("expiré depuis {} jours", -reste));
                    } else if reste < 15 {
                        ui.colored_label(Color32::from_rgb(240, 160, 60), format!("{reste} jours (bientôt expiré)"));
                    } else {
                        ui.label(format!("{reste} jours"));
                    }
                    ui.end_row();
                    ui.label("Noms couverts");
                    ui.label(i.noms.iter().take(12).cloned().collect::<Vec<_>>().join(", ") + if i.noms.len() > 12 { "…" } else { "" });
                    ui.end_row();
                    ui.label("Empreinte SHA-256");
                    ui.label(RichText::new(empreinte).monospace().small());
                    ui.end_row();
                });
            }
        }
    }
}

fn jours_aujourdhui() -> i64 {
    (maintenant() / 86400) as i64
}

impl Outil for Sites {
    fn nom(&self) -> &'static str {
        "🌐 Sites : ping, panne, cadenas"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Sites web");
        ui.horizontal(|ui| {
            for (k, n) in ["📈 Ping de plusieurs sites", "🚧 En panne pour tout le monde ?", "🔒 Certificat d'un site"].iter().enumerate() {
                ui.selectable_value(&mut self.onglet, k, *n);
            }
        });
        ui.separator();
        match self.onglet {
            0 => self.ui_ping(ui),
            1 => self.ui_panne(ui),
            _ => self.ui_cert(ui),
        }
    }
}

// ===================================================================================================
// 🏠 Serveurs de la maison : musique, photos, impression, messages secrets (725, 726, 727, 704)
// ===================================================================================================

const PORT_MAISON: u16 = 8098;
const EXT_MUSIQUE: [&str; 7] = ["mp3", "m4a", "aac", "ogg", "opus", "flac", "wav"];
const EXT_PHOTOS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];

#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(default)]
struct ReglagesMaison {
    musique: String,
    photos: String,
    cle: String,
    impression_auto: bool,
}

#[derive(Default)]
struct EtatMaison {
    cle: Mutex<String>,
    musique: Mutex<Vec<PathBuf>>,
    photos: Mutex<Vec<PathBuf>>,
    miniatures: Mutex<HashMap<usize, Vec<u8>>>,
    secrets: Mutex<HashMap<String, (String, Instant)>>,
    lus: Mutex<Vec<String>>,
    recus: Mutex<Vec<PathBuf>>,
    auto: AtomicBool,
    marche: AtomicBool,
    journal: Mutex<Vec<String>>,
}

fn imprimer(p: &Path) -> bool {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verbe, f) = (w("print"), w(&p.to_string_lossy()));
    unsafe { ShellExecuteW(std::ptr::null_mut(), verbe.as_ptr(), f.as_ptr(), std::ptr::null(), std::ptr::null(), 0) as isize > 32 }
}

fn miniature(p: &Path) -> Option<Vec<u8>> {
    let i = image::open(p).ok()?.thumbnail(320, 320).to_rgb8();
    let mut out = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 75).encode_image(&i).ok()?;
    Some(out)
}

fn servir_maison(e: Arc<EtatMaison>, mut s: TcpStream) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(15)));
    let Ok(c) = s.try_clone() else { return };
    let mut lecteur = BufReader::new(c);
    let Some(r) = lire_req(&mut lecteur) else { return };
    let html = "text/html; charset=utf-8";
    // messages secrets : pas besoin de la clé, le lien suffit
    if let Some(id) = r.chemin.strip_prefix("/s/") {
        if let Some(id) = id.strip_suffix("/lire") {
            let m = e.secrets.lock().unwrap().remove(id);
            match m {
                Some((t, _)) => {
                    e.lus.lock().unwrap().push(id.to_string());
                    repondre(&mut s, "200 OK", html, &page("🤫 Message secret", &format!("<p style='font-size:20px;white-space:pre-wrap'>{}</p><p><small>Ce message vient d'être effacé : il ne pourra plus être relu.</small></p>", echapper(&t))));
                }
                None => repondre(&mut s, "404 Not Found", html, &page("🤫 Message secret", "<p>Ce message a déjà été lu, ou il a expiré.</p>")),
            }
        } else {
            let existe = e.secrets.lock().unwrap().contains_key(id);
            let corps = if existe { format!("<p>Quelqu'un t'a laissé un message qui s'effacera dès que tu l'auras lu.</p><a class=b href='/s/{}/lire'>👀 Lire le message</a>", echapper(id)) } else { "<p>Ce message a déjà été lu, ou il a expiré.</p>".into() };
            repondre(&mut s, "200 OK", html, &page("🤫 Message secret", &corps));
        }
        return;
    }
    let cle = e.cle.lock().unwrap().clone();
    if r.param("k") != cle {
        repondre(&mut s, "403 Forbidden", "text/plain; charset=utf-8", "Lien incomplet : scanne à nouveau le QR code.".as_bytes());
        return;
    }
    let k = format!("k={cle}");
    let indice = |pre: &str| r.chemin.strip_prefix(pre).and_then(|x| x.parse::<usize>().ok());
    if r.chemin == "/" {
        let (nm, np) = (e.musique.lock().unwrap().len(), e.photos.lock().unwrap().len());
        let corps = format!("<a class=b href='/musique?{k}'>🎵 Musique ({nm})</a><a class=b href='/photos?{k}'>🖼 Photos ({np})</a><a class=b href='/imprimer?{k}'>🖨 Imprimer un fichier</a>");
        repondre(&mut s, "200 OK", html, &page("🏠 La maison", &corps));
    } else if r.chemin == "/musique" {
        let liste: String = e.musique.lock().unwrap().iter().enumerate().map(|(i, p)| format!("<li data-i={i}>{}</li>", echapper(&p.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()))).collect();
        let corps = format!("<audio id=a controls></audio><ul id=l style='list-style:none;padding:0'>{liste}</ul><script>const L=[...document.querySelectorAll('li')];let c=-1;function j(n){{if(n<0||n>=L.length)return;L.forEach(x=>x.className='');c=n;L[n].className='on';a.src='/m/'+L[n].dataset.i+'?{k}';a.play()}}L.forEach((x,n)=>x.onclick=()=>j(n));a.onended=()=>j(c+1)</script>");
        repondre(&mut s, "200 OK", html, &page("🎵 Musique", &corps));
    } else if let Some(i) = indice("/m/") {
        let p = e.musique.lock().unwrap().get(i).cloned();
        match p {
            Some(p) => envoyer_fichier(&mut s, &p, r.plage),
            None => repondre(&mut s, "404 Not Found", "text/plain", b"?"),
        }
    } else if r.chemin == "/photos" {
        let n = e.photos.lock().unwrap().len();
        let grille: String = (0..n).map(|i| format!("<a href='/p/{i}?{k}'><img loading=lazy src='/v/{i}?{k}'></a>")).collect();
        repondre(&mut s, "200 OK", html, &page("🖼 Photos", &format!("<div class=g>{grille}</div>")));
    } else if let Some(i) = indice("/v/") {
        let deja = e.miniatures.lock().unwrap().get(&i).cloned();
        let m = deja.or_else(|| {
            let p = e.photos.lock().unwrap().get(i).cloned()?;
            let m = miniature(&p)?;
            e.miniatures.lock().unwrap().insert(i, m.clone());
            Some(m)
        });
        match m {
            Some(m) => repondre(&mut s, "200 OK", "image/jpeg", &m),
            None => repondre(&mut s, "404 Not Found", "text/plain", b"?"),
        }
    } else if let Some(i) = indice("/p/") {
        let p = e.photos.lock().unwrap().get(i).cloned();
        match p {
            Some(p) => envoyer_fichier(&mut s, &p, None),
            None => repondre(&mut s, "404 Not Found", "text/plain", b"?"),
        }
    } else if r.chemin == "/imprimer" {
        let corps = format!("<p>Choisis un fichier (PDF, photo, document) : il part vers le PC{}.</p><input type=file id=f><p><button onclick=e()>🖨 Envoyer</button></p><p id=m></p><script>async function e(){{const x=f.files[0];if(!x)return;m.textContent='Envoi…';const r=await fetch('/envoyer?{k}&nom='+encodeURIComponent(x.name),{{method:'POST',body:x}});m.textContent=await r.text()}}</script>", if e.auto.load(Relaxed) { " et s'imprime tout de suite" } else { ", qui te demandera de l'imprimer" });
        repondre(&mut s, "200 OK", html, &page("🖨 Imprimer", &corps));
    } else if r.chemin == "/envoyer" && r.methode == "POST" {
        if r.longueur > 100_000_000 {
            repondre(&mut s, "413 Payload Too Large", "text/plain; charset=utf-8", "Fichier trop gros (100 Mo maximum).".as_bytes());
            return;
        }
        let d = base().join("imprimer");
        let _ = std::fs::create_dir_all(&d);
        let nom = crate::telephone::nom_recu(r.param("nom"));
        let p = (1..).map(|i| if i == 1 { d.join(&nom) } else { d.join(format!("{i}-{nom}")) }).find(|p| !p.exists()).unwrap();
        let mut b = vec![];
        let _ = lecteur.take(r.longueur).read_to_end(&mut b);
        if std::fs::write(&p, &b).is_err() {
            repondre(&mut s, "500 Internal Server Error", "text/plain; charset=utf-8", "Le PC n'a pas pu enregistrer le fichier.".as_bytes());
            return;
        }
        e.journal.lock().unwrap().push(format!("🖨 Reçu : {nom}"));
        let msg = if e.auto.load(Relaxed) {
            if imprimer(&p) { "✅ Envoyé à l'imprimante." } else { "✅ Reçu sur le PC (impression automatique impossible pour ce type de fichier)." }
        } else {
            crate::systeme::notifier("🖨 Fichier à imprimer", &nom);
            "✅ Reçu sur le PC : il reste à cliquer sur « Imprimer » là-bas."
        };
        e.recus.lock().unwrap().push(p);
        repondre(&mut s, "200 OK", "text/plain; charset=utf-8", msg.as_bytes());
    } else {
        repondre(&mut s, "404 Not Found", "text/plain", b"?");
    }
}

pub struct ServeursMaison {
    r: ReglagesMaison,
    e: Arc<EtatMaison>,
    qr: Option<(String, egui::TextureHandle)>,
    erreur: Arc<Mutex<String>>,
    secret: String,
    liens: Vec<(String, String)>,
}

impl ServeursMaison {
    pub fn new() -> Self {
        let mut r: ReglagesMaison = charger("serveurs_maison");
        if r.cle.is_empty() {
            r.cle = crate::telephone::nouvelle_cle();
            enregistrer("serveurs_maison", &r);
        }
        let e = Arc::new(EtatMaison::default());
        *e.cle.lock().unwrap() = r.cle.clone();
        e.auto.store(r.impression_auto, Relaxed);
        let s = ServeursMaison { r, e, qr: None, erreur: Arc::default(), secret: String::new(), liens: vec![] };
        s.relister();
        s
    }

    fn relister(&self) {
        let (e, m, p) = (self.e.clone(), self.r.musique.clone(), self.r.photos.clone());
        std::thread::spawn(move || {
            let mut mu = if m.is_empty() { vec![] } else { lister(Path::new(&m), &EXT_MUSIQUE, 20_000) };
            mu.sort();
            let mut ph = if p.is_empty() { vec![] } else { lister(Path::new(&p), &EXT_PHOTOS, 20_000) };
            ph.sort_by_key(|x| std::cmp::Reverse(std::fs::metadata(x).and_then(|m| m.modified()).ok()));
            *e.musique.lock().unwrap() = mu;
            *e.photos.lock().unwrap() = ph;
            e.miniatures.lock().unwrap().clear();
        });
    }

    fn demarrer(&self) {
        if self.e.marche.swap(true, Relaxed) {
            return;
        }
        let (e, er) = (self.e.clone(), self.erreur.clone());
        std::thread::spawn(move || {
            let l = match TcpListener::bind(("0.0.0.0", PORT_MAISON)) {
                Ok(l) => l,
                Err(x) => {
                    *er.lock().unwrap() = format!("Port {PORT_MAISON} occupé : {x}");
                    e.marche.store(false, Relaxed);
                    return;
                }
            };
            let _ = l.set_nonblocking(true);
            while e.marche.load(Relaxed) {
                match l.accept() {
                    Ok((s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let e = e.clone();
                        std::thread::spawn(move || servir_maison(e, s));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(50)),
                }
                e.secrets.lock().unwrap().retain(|_, (_, t)| t.elapsed() < Duration::from_secs(86400));
            }
        });
    }
}

impl Outil for ServeursMaison {
    fn nom(&self) -> &'static str {
        "🏠 Serveur de la maison"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Serveur de la maison");
        ui.weak("Ton PC devient un petit serveur pour les téléphones de la maison (même Wi-Fi) : écouter ta musique, voir les photos de famille, imprimer depuis le téléphone. Rien ne passe par internet.");
        let avant = self.r.clone();
        let marche = self.e.marche.load(Relaxed);
        ui.horizontal(|ui| {
            if !marche {
                if ui.button(RichText::new("▶ Démarrer le serveur").strong()).clicked() {
                    self.erreur.lock().unwrap().clear();
                    self.demarrer();
                }
            } else if ui.button("⏹ Arrêter").clicked() {
                self.e.marche.store(false, Relaxed);
            }
            if ui.button("🔑 Changer la clé").on_hover_text("Les anciens liens et QR codes ne marcheront plus.").clicked() {
                self.r.cle = crate::telephone::nouvelle_cle();
                *self.e.cle.lock().unwrap() = self.r.cle.clone();
            }
        });
        let er = self.erreur.lock().unwrap().clone();
        if !er.is_empty() {
            ui.colored_label(Color32::LIGHT_RED, er);
        }
        let lien = format!("http://{}:{PORT_MAISON}/?k={}", ip(), self.r.cle);
        if marche {
            ui.horizontal(|ui| {
                if self.qr.as_ref().is_none_or(|q| q.0 != lien) {
                    self.qr = qr_texture(ui.ctx(), "qr_maison", &lien).map(|t| (lien.clone(), t));
                }
                if let Some((_, t)) = &self.qr {
                    ui.image(egui::load::SizedTexture::new(t.id(), Vec2::splat(140.0)));
                }
                ui.vertical(|ui| {
                    ui.label("Scanne ce QR code avec le téléphone, ou ouvre :");
                    ui.monospace(&lien);
                    if ui.small_button("📋 Copier le lien").clicked() {
                        ui.ctx().copy_text(lien.clone());
                    }
                });
            });
        }
        ui.separator();
        egui::Grid::new("maison").num_columns(3).spacing([10.0, 8.0]).show(ui, |ui| {
            ui.label("🎵 Musique");
            ui.label(if self.r.musique.is_empty() { "aucun dossier".to_string() } else { format!("{} ({} morceaux)", self.r.musique, self.e.musique.lock().unwrap().len()) });
            if ui.button("📂 Choisir").clicked() {
                if let Some(d) = rfd::FileDialog::new().pick_folder() {
                    self.r.musique = d.to_string_lossy().into_owned();
                }
            }
            ui.end_row();
            ui.label("🖼 Photos");
            ui.label(if self.r.photos.is_empty() { "aucun dossier".to_string() } else { format!("{} ({} photos)", self.r.photos, self.e.photos.lock().unwrap().len()) });
            if ui.button("📂 Choisir").clicked() {
                if let Some(d) = rfd::FileDialog::new().pick_folder() {
                    self.r.photos = d.to_string_lossy().into_owned();
                }
            }
            ui.end_row();
            ui.label("🖨 Impression");
            ui.checkbox(&mut self.r.impression_auto, "Imprimer tout de suite ce qui arrive du téléphone");
            ui.label("");
            ui.end_row();
        });
        if ui.small_button("🔄 Relire les dossiers").clicked() {
            self.relister();
        }
        let recus = self.e.recus.lock().unwrap().clone();
        if !recus.is_empty() {
            ui.label(RichText::new("Fichiers reçus pour l'impression").strong());
            for p in recus.iter().rev().take(8) {
                ui.horizontal(|ui| {
                    ui.label(p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                    if ui.small_button("🖨 Imprimer").clicked() && !imprimer(p) {
                        crate::outil::ouvrir(p);
                    }
                    if ui.small_button("👁 Ouvrir").clicked() {
                        crate::outil::ouvrir(p);
                    }
                });
            }
        }
        ui.separator();
        ui.label(RichText::new("🤫 Message secret qui s'efface après lecture").strong());
        ui.weak("Pour quelqu'un de la maison : le lien ne marche qu'une fois, sur le même Wi-Fi, et le message disparaît dès qu'il est lu (ou au bout de 24 h).");
        ui.add(egui::TextEdit::multiline(&mut self.secret).desired_rows(2).desired_width(f32::INFINITY));
        if ui.add_enabled(marche && !self.secret.trim().is_empty(), egui::Button::new("🔗 Créer le lien")).clicked() {
            let id = crate::telephone::nouvelle_cle();
            self.e.secrets.lock().unwrap().insert(id.clone(), (std::mem::take(&mut self.secret), Instant::now()));
            let l = format!("http://{}:{PORT_MAISON}/s/{id}", ip());
            ui.ctx().copy_text(l.clone());
            self.liens.push((id, l));
        }
        if !marche {
            ui.weak("Démarre le serveur pour créer un lien.");
        }
        let lus = self.e.lus.lock().unwrap().clone();
        for (id, l) in self.liens.iter().rev().take(5) {
            ui.horizontal(|ui| {
                ui.monospace(l);
                ui.label(if lus.contains(id) { "✅ lu (effacé)" } else { "⏳ pas encore lu" });
            });
        }
        if self.r != avant {
            self.e.auto.store(self.r.impression_auto, Relaxed);
            if self.r.musique != avant.musique || self.r.photos != avant.photos {
                self.relister();
            }
            enregistrer("serveurs_maison", &self.r);
        }
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }
}

// ===================================================================================================
// 🐢 Pourquoi internet est lent ? et qualité du Wi-Fi heure par heure (728, 729)
// ===================================================================================================

#[derive(Default, Clone, Debug, PartialEq)]
pub struct EtatWifi {
    pub ssid: String,
    pub signal: Option<u32>,
    pub canal: Option<u32>,
    pub debit: Option<f32>,
}

/// Lit « netsh wlan show interfaces » (français ou anglais).
pub fn lire_wifi(t: &str) -> EtatWifi {
    let mut e = EtatWifi::default();
    for l in t.lines() {
        let Some((k, v)) = l.split_once(':') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let nombre = |s: &str| s.split(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').find(|x| !x.is_empty()).and_then(|x| x.replace(',', ".").parse::<f32>().ok());
        if k == "SSID" {
            e.ssid = v.to_string();
        } else if k.starts_with("Signal") {
            e.signal = nombre(v).map(|x| x as u32);
        } else if k.starts_with("Canal") || k.starts_with("Channel") {
            e.canal = nombre(v).map(|x| x as u32);
        } else if k.contains("ception") || k.starts_with("Receive rate") {
            e.debit = nombre(v);
        }
    }
    e
}

/// Canaux des réseaux Wi-Fi voisins (« netsh wlan show networks mode=bssid »).
pub fn canaux_voisins(t: &str) -> Vec<(String, u32, u32)> {
    let (mut v, mut ssid, mut signal) = (vec![], String::new(), 0);
    for l in t.lines() {
        let Some((k, val)) = l.split_once(':') else { continue };
        let (k, val) = (k.trim(), val.trim());
        if k.starts_with("SSID") {
            ssid = val.to_string();
        } else if k.starts_with("Signal") {
            signal = val.trim_end_matches('%').trim().parse().unwrap_or(0);
        } else if k.starts_with("Canal") || k.starts_with("Channel") {
            if let Ok(c) = val.parse() {
                v.push((if ssid.is_empty() { "(caché)".into() } else { ssid.clone() }, c, signal));
            }
        }
    }
    v
}

/// Temps moyen et réussites d'un « ping » Windows (langue indifférente).
pub fn lire_ping(t: &str) -> (u32, Option<f32>) {
    let mut v = vec![];
    for l in t.lines().filter(|l| l.contains("TTL=") || l.contains("ttl=")) {
        if let Some(i) = l.find("ms") {
            let avant = l[..i].trim_end();
            let n: String = avant.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
            v.push(n.parse::<f32>().unwrap_or(0.5));
        }
    }
    (v.len() as u32, (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32))
}

fn passerelle() -> Option<String> {
    let t = commande("ipconfig", &[]);
    let mut dedans = false;
    for l in t.lines() {
        if l.contains("Passerelle") || l.contains("Gateway") {
            dedans = true;
        }
        if dedans {
            let v = l.rsplit(':').next().unwrap_or("").trim();
            if v.split('.').count() == 4 && v.split('.').all(|x| x.parse::<u8>().is_ok()) {
                return Some(v.to_string());
            }
            if !l.contains("Passerelle") && !l.contains("Gateway") && !l.trim().is_empty() && !l.starts_with(' ') {
                dedans = false;
            }
        }
    }
    None
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
struct Mesure {
    t: u64,
    s: i32,
    p: f32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct JournalWifi {
    actif: bool,
    mesures: Vec<Mesure>,
}

impl Default for JournalWifi {
    fn default() -> Self {
        JournalWifi { actif: true, mesures: vec![] }
    }
}

type Etapes = Arc<Mutex<Vec<(u8, String, String)>>>;

pub struct WifiLent {
    onglet: usize,
    j: Arc<Mutex<JournalWifi>>,
    etapes: Etapes,
    en_cours: Arc<AtomicBool>,
    voisins: Arc<Mutex<Option<(EtatWifi, Vec<(String, u32, u32)>)>>>,
}

fn diagnostic(et: Etapes, fin: Arc<AtomicBool>) {
    let dire = |n: u8, t: &str, d: String| et.lock().unwrap().push((n, t.to_string(), d));
    let w = lire_wifi(&commande("netsh", &["wlan", "show", "interfaces"]));
    match w.signal {
        Some(s) => {
            let n = if s >= 70 { 0 } else if s >= 45 { 1 } else { 2 };
            let bande = if w.canal.is_some_and(|c| c <= 14) { "2,4 GHz (porte loin, mais lent et encombré)" } else { "5 GHz (rapide, mais traverse mal les murs)" };
            dire(n, "📶 Wi-Fi", format!("Signal {s} % sur « {} », canal {} en {bande}{}.{}", w.ssid, w.canal.unwrap_or(0), w.debit.map(|d| format!(", liaison à {d:.0} Mbit/s")).unwrap_or_default(), match n {
                0 => "",
                1 => " Signal moyen : rapproche-toi de la box ou enlève les obstacles (murs, aquarium, micro-ondes).",
                _ => " Signal faible : c'est sans doute ça ! Rapproche-toi de la box, ou ajoute un répéteur Wi-Fi.",
            }));
            let voisins = canaux_voisins(&commande("netsh", &["wlan", "show", "networks", "mode=bssid"]));
            if let Some(c) = w.canal {
                let meme = voisins.iter().filter(|v| v.0 != w.ssid && (v.1 as i32 - c as i32).abs() < if c <= 14 { 4 } else { 1 }).count();
                if meme >= 4 {
                    dire(1, "📡 Voisins", format!("{meme} autres réseaux Wi-Fi utilisent le même canal que toi : ils se gênent. Dans les réglages de ta box, choisis un autre canal (ou « automatique »)."));
                } else {
                    dire(0, "📡 Voisins", format!("{meme} autre(s) réseau(x) sur ton canal : pas de bouchon."));
                }
            }
        }
        None => dire(0, "🔌 Connexion", "Pas de Wi-Fi utilisé : tu es sans doute branché par câble, c'est le plus stable.".into()),
    }
    let gw = passerelle();
    let ping_box = gw.as_ref().map(|g| lire_ping(&commande("ping", &["-n", "6", "-w", "1000", g])));
    match (&gw, ping_box) {
        (Some(g), Some((ok, Some(ms)))) => {
            let n = if ok < 5 { 2 } else if ms > 30.0 { 1 } else { 0 };
            dire(n, "📦 Box", format!("La box ({g}) répond en {ms:.0} ms, {ok}/6 réponses.{}", match n {
                0 => "",
                1 => " C'est lent pour une box à côté : le Wi-Fi est encombré.",
                _ => " Des réponses se perdent entre le PC et la box : le problème est chez toi (Wi-Fi).",
            }));
        }
        (Some(g), _) => dire(2, "📦 Box", format!("La box ({g}) ne répond pas au ping. Redémarre-la (débranche 30 secondes).")),
        (None, _) => dire(2, "📦 Box", "Pas de box trouvée : le PC n'est pas connecté au réseau.".into()),
    }
    let (ok, ms) = lire_ping(&commande("ping", &["-n", "6", "-w", "2000", "1.1.1.1"]));
    match ms {
        Some(ms) => {
            let n = if ok < 5 { 2 } else if ms > 80.0 { 1 } else { 0 };
            dire(n, "🌍 Internet", format!("Internet répond en {ms:.0} ms, {ok}/6 réponses.{}", match n {
                0 => "",
                1 => " Temps de réponse élevé : quelqu'un télécharge ou regarde une vidéo sur le réseau, ou ton fournisseur est chargé.",
                _ => " Des paquets se perdent après la box : appelle ton fournisseur si ça dure.",
            }));
        }
        None => dire(2, "🌍 Internet", "Internet ne répond pas du tout. Regarde les voyants de la box.".into()),
    }
    let t = Instant::now();
    let resolu = ["wikipedia.org", "example.com", "lemonde.fr"].iter().filter(|d| (**d, 443).to_socket_addrs().is_ok()).count();
    let dns = t.elapsed().as_millis() / 3;
    if resolu == 0 {
        dire(2, "📖 DNS", "Les noms de sites ne sont pas trouvés : le DNS de ta box est en panne. Essaie l'outil « DNS » d'Outils.".into());
    } else {
        dire(if dns > 250 { 1 } else { 0 }, "📖 DNS", format!("Trouver l'adresse d'un site prend {dns} ms.{}", if dns > 250 { " C'est lent : un DNS plus rapide (Cloudflare 1.1.1.1) aiderait." } else { "" }));
    }
    let t = Instant::now();
    let ag = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build();
    match ag.get("https://speed.cloudflare.com/__down?bytes=15000000").call() {
        Ok(r) => {
            let n = std::io::copy(&mut r.into_reader().take(15_000_000), &mut std::io::sink()).unwrap_or(0);
            let mbps = n as f32 * 8.0 / 1_000_000.0 / t.elapsed().as_secs_f32().max(0.01);
            dire(if mbps < 5.0 { 2 } else if mbps < 20.0 { 1 } else { 0 }, "⬇ Débit", format!("Téléchargement à {mbps:.0} Mbit/s.{}", if mbps < 5.0 { " Très lent : une vidéo HD a besoin de 5 Mbit/s." } else if mbps < 20.0 { " Correct pour une personne, juste pour toute la famille." } else { "" }));
        }
        Err(e) => dire(1, "⬇ Débit", format!("Mesure impossible : {e}")),
    }
    let pires = et.lock().unwrap().iter().map(|x| x.0).max().unwrap_or(0);
    dire(pires, "🧾 Conclusion", match pires {
        0 => "Tout va bien de ce côté. Si un site est lent, c'est peut-être lui (essaie l'outil « Sites »).".into(),
        1 => "Quelques points moyens : regarde les lignes en orange, ce sont les pistes.".into(),
        _ => "Le problème est trouvé : regarde les lignes en rouge.".into(),
    });
    fin.store(false, Relaxed);
}

impl WifiLent {
    pub fn new() -> Self {
        let j: Arc<Mutex<JournalWifi>> = Arc::new(Mutex::new(charger("wifi_journal")));
        let j2 = j.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(60));
            loop {
                if j2.lock().unwrap().actif && crate::outil::jeu_actif().is_none() {
                    let w = lire_wifi(&commande("netsh", &["wlan", "show", "interfaces"]));
                    let p = temps_tcp("1.1.1.1", 443).unwrap_or(-1.0);
                    let mut g = j2.lock().unwrap();
                    let limite = maintenant().saturating_sub(7 * 86400);
                    g.mesures.retain(|m| m.t >= limite);
                    g.mesures.push(Mesure { t: maintenant(), s: w.signal.map(|x| x as i32).unwrap_or(-1), p });
                    enregistrer("wifi_journal", &*g);
                }
                std::thread::sleep(Duration::from_secs(300));
            }
        });
        WifiLent { onglet: 0, j, etapes: Arc::default(), en_cours: Arc::default(), voisins: Arc::default() }
    }

    fn ui_diag(&mut self, ui: &mut egui::Ui) {
        ui.label("Teste un par un le Wi-Fi, la box, internet, le DNS et le débit, et te dit où ça coince. Ça prend environ 30 secondes.");
        let en_cours = self.en_cours.load(Relaxed);
        if ui.add_enabled(!en_cours, egui::Button::new(RichText::new("🔍 Lancer le diagnostic").strong())).clicked() {
            self.etapes.lock().unwrap().clear();
            self.en_cours.store(true, Relaxed);
            let (e, f) = (self.etapes.clone(), self.en_cours.clone());
            std::thread::spawn(move || diagnostic(e, f));
        }
        for (n, t, d) in self.etapes.lock().unwrap().iter() {
            let c = [Color32::from_rgb(110, 210, 120), Color32::from_rgb(240, 170, 60), Color32::from_rgb(240, 90, 90)][(*n).min(2) as usize];
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(c, "●");
                ui.label(RichText::new(t).strong());
                ui.label(d);
            });
        }
        if en_cours {
            ui.spinner();
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
    }

    fn ui_journal(&mut self, ui: &mut egui::Ui) {
        let mut j = self.j.lock().unwrap();
        if ui.checkbox(&mut j.actif, "Mesurer le Wi-Fi toutes les 5 minutes (gardé 7 jours)").changed() {
            enregistrer("wifi_journal", &*j);
        }
        if j.mesures.len() < 3 {
            ui.label("Pas encore assez de mesures : reviens dans quelques heures (Outils doit rester ouvert).");
            return;
        }
        let decal = crate::pressepapiers::decalage();
        let mut par_heure = [(0f32, 0u32, 0f32, 0u32); 24];
        for m in &j.mesures {
            let h = ((m.t as i64 + decal) / 3600).rem_euclid(24) as usize;
            if m.s >= 0 {
                par_heure[h].0 += m.s as f32;
                par_heure[h].1 += 1;
            }
            if m.p >= 0.0 {
                par_heure[h].2 += m.p;
                par_heure[h].3 += 1;
            }
        }
        ui.label(RichText::new("Signal Wi-Fi moyen selon l'heure (barres) et temps de réponse d'internet (points)").strong());
        let (rect, rep) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 220.0), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 6.0, Color32::from_gray(22));
        let zone = rect.shrink2(Vec2::new(6.0, 18.0));
        let pmax = par_heure.iter().filter(|x| x.3 > 0).map(|x| x.2 / x.3 as f32).fold(50.0f32, f32::max);
        let lb = zone.width() / 24.0;
        for (h, (s, ns, pi, np)) in par_heure.iter().enumerate() {
            let x = zone.left() + h as f32 * lb;
            if *ns > 0 {
                let v = s / *ns as f32;
                let c = if v >= 70.0 { Color32::from_rgb(90, 190, 110) } else if v >= 45.0 { Color32::from_rgb(230, 170, 60) } else { Color32::from_rgb(230, 90, 90) };
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(x + 2.0, zone.bottom() - v / 100.0 * zone.height()), egui::pos2(x + lb - 2.0, zone.bottom())), 2.0, c);
            }
            if *np > 0 {
                let v = pi / *np as f32;
                p.circle_filled(egui::pos2(x + lb / 2.0, zone.bottom() - v / pmax * zone.height()), 3.5, Color32::from_rgb(120, 180, 255));
            }
            if h % 3 == 0 {
                p.text(egui::pos2(x + lb / 2.0, rect.bottom() - 2.0), egui::Align2::CENTER_BOTTOM, format!("{h}h"), egui::FontId::proportional(11.0), Color32::GRAY);
            }
        }
        if let Some(pos) = rep.hover_pos() {
            let h = (((pos.x - zone.left()) / lb) as usize).min(23);
            let (s, ns, pi, np) = par_heure[h];
            rep.on_hover_text(format!("{h} h : signal {}, internet {}", if ns > 0 { format!("{:.0} %", s / ns as f32) } else { "—".into() }, if np > 0 { format!("{:.0} ms", pi / np as f32) } else { "—".into() }));
        }
        let pires = (0..24).filter(|h| par_heure[*h].3 > 0).max_by(|a, b| (par_heure[*a].2 / par_heure[*a].3 as f32).total_cmp(&(par_heure[*b].2 / par_heure[*b].3 as f32)));
        if let Some(h) = pires {
            ui.label(format!("Heure la plus chargée : vers {h} h (c'est souvent le soir, quand tout le monde regarde des vidéos)."));
        }
        drop(j);
        ui.separator();
        ui.label(RichText::new("Réseaux voisins et leurs canaux").strong());
        if ui.button("🔄 Scanner").clicked() || self.voisins.lock().unwrap().is_none() {
            let v = self.voisins.clone();
            *v.lock().unwrap() = Some((EtatWifi::default(), vec![]));
            std::thread::spawn(move || {
                let w = lire_wifi(&commande("netsh", &["wlan", "show", "interfaces"]));
                let n = canaux_voisins(&commande("netsh", &["wlan", "show", "networks", "mode=bssid"]));
                *v.lock().unwrap() = Some((w, n));
            });
        }
        if let Some((w, v)) = self.voisins.lock().unwrap().clone() {
            for (titre, canaux) in [("2,4 GHz", (1..=13).collect::<Vec<u32>>()), ("5 GHz", vec![36, 40, 44, 48, 52, 56, 60, 64, 100, 104, 108, 112, 116, 120, 124, 128, 132, 136, 140, 149, 153, 157, 161, 165])] {
                ui.label(titre);
                ui.horizontal_wrapped(|ui| {
                    for c in canaux {
                        let n = v.iter().filter(|x| x.1 == c).count();
                        let moi = w.canal == Some(c);
                        let txt = RichText::new(format!("{c}\n{}", "▮".repeat(n.min(8)))).monospace().size(11.0);
                        ui.label(if moi { txt.color(Color32::from_rgb(120, 180, 255)).strong() } else if n > 0 { txt } else { txt.weak() }).on_hover_text(v.iter().filter(|x| x.1 == c).map(|x| format!("{} ({} %)", x.0, x.2)).collect::<Vec<_>>().join("\n"));
                    }
                });
            }
            ui.weak("En bleu : ton canal. Plus un canal a de barres, plus il est encombré.");
        }
    }
}

impl Outil for WifiLent {
    fn nom(&self) -> &'static str {
        "🐢 Pourquoi internet est lent ?"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Pourquoi internet est lent ?");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.onglet, 0, "🔍 Diagnostic");
            ui.selectable_value(&mut self.onglet, 1, "📊 Wi-Fi heure par heure");
        });
        ui.separator();
        if self.onglet == 0 {
            self.ui_diag(ui);
        } else {
            self.ui_journal(ui);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lectures() {
        let t = "    Nom                    : Wi-Fi\n    SSID                   : MaBox\n    BSSID                  : aa:bb\n    Canal                  : 36\n    R\u{e9}ception (Mbits/s)    : 433\n    Signal                 : 86%\n";
        let w = lire_wifi(t);
        assert_eq!((w.ssid.as_str(), w.signal, w.canal, w.debit), ("MaBox", Some(86), Some(36), Some(433.0)));
        let p = "Reply from 1.1.1.1: bytes=32 time=12ms TTL=57\nR\u{e9}ponse de 1.1.1.1 : octets=32 temps=14 ms TTL=57\nD\u{e9}lai d'attente de la demande d\u{e9}pass\u{e9}.\n";
        assert_eq!(lire_ping(p), (2, Some(13.0)));
        let n = canaux_voisins("SSID 1 : A\n    Signal : 80%\n    Canal : 6\nSSID 2 : B\n    Signal : 30%\n    Channel : 11\n");
        assert_eq!(n, vec![("A".into(), 6, 80), ("B".into(), 11, 30)]);
        assert_eq!(jours(1970, 1, 1), 0);
        assert_eq!(jours(2026, 12, 2), 20789);
    }
}
