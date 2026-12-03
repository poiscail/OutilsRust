//! Fichiers, suite : remplir un formulaire PDF et extraire ses images (750, 751), chercher du texte dans des
//! photos de documents (753), archiver les vieux fichiers sur un disque externe (754), historique des versions
//! d'un fichier (757), aperçu de n'importe quel fichier (761).
use crate::outil::{base, charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Color32, RichText, Vec2};
use lopdf::{Document, Object, ObjectId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn taille(o: u64) -> String {
    crate::disque::taille_lisible(o)
}

fn secondes(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// « 02/12/2026 14:05 » (heure locale).
fn date_lisible(s: i64) -> String {
    let t = s + crate::pressepapiers::decalage();
    let (a, m, j) = crate::pressepapiers::civil(t.div_euclid(86400));
    let r = t.rem_euclid(86400);
    format!("{j:02}/{m:02}/{a} {:02}:{:02}", r / 3600, r / 60 % 60)
}

/// Minuscules sans accents, pour chercher sans se soucier de « é » ou « É ».
pub fn simplifier(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).map(|c| match c {
        'à' | 'â' | 'ä' | 'á' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' => 'i',
        'ô' | 'ö' | 'ó' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ç' => 'c',
        'ÿ' => 'y',
        c => c,
    }).collect()
}

// ===================================================================================================
// 📄 PDF : formulaire et images (750, 751)
// ===================================================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct Champ {
    pub id: ObjectId,
    pub nom: String,
    pub genre: String,
    pub valeur: String,
    pub choix: Vec<String>,
}

fn texte_pdf(o: &Object) -> String {
    match o {
        Object::String(b, _) => {
            if b.starts_with(&[0xfe, 0xff]) {
                let u: Vec<u16> = b[2..].chunks(2).filter(|c| c.len() == 2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                String::from_utf16_lossy(&u)
            } else {
                b.iter().map(|x| *x as char).collect()
            }
        }
        Object::Name(n) => String::from_utf8_lossy(n).into_owned(),
        _ => String::new(),
    }
}

fn chaine_pdf(s: &str) -> Object {
    if s.chars().all(|c| (c as u32) < 128) {
        Object::String(s.as_bytes().to_vec(), lopdf::StringFormat::Literal)
    } else {
        let mut b = vec![0xfe, 0xff];
        for u in s.encode_utf16() {
            b.extend_from_slice(&u.to_be_bytes());
        }
        Object::String(b, lopdf::StringFormat::Hexadecimal)
    }
}

fn dico(doc: &Document, o: &Object) -> Option<lopdf::Dictionary> {
    match o {
        Object::Reference(r) => doc.get_object(*r).ok()?.as_dict().ok().cloned(),
        Object::Dictionary(d) => Some(d.clone()),
        _ => None,
    }
}

/// États « coché » d'un bouton : noms des apparences autres que Off (sur lui ou ses widgets).
fn etats(doc: &Document, d: &lopdf::Dictionary) -> Vec<String> {
    let mut v = vec![];
    let mut widgets = vec![d.clone()];
    if let Ok(Object::Array(k)) = d.get(b"Kids") {
        widgets.extend(k.iter().filter_map(|x| dico(doc, x)));
    }
    for w in widgets {
        if let Some(n) = w.get(b"AP").ok().and_then(|ap| dico(doc, ap)).and_then(|ap| ap.get(b"N").ok().and_then(|n| dico(doc, n))) {
            for (k, _) in n.iter() {
                let k = String::from_utf8_lossy(k).into_owned();
                if k != "Off" && !v.contains(&k) {
                    v.push(k);
                }
            }
        }
    }
    v
}

fn parcourir(doc: &Document, id: ObjectId, parent: &str, ft: &str, out: &mut Vec<Champ>) {
    let Ok(d) = doc.get_object(id).and_then(|o| o.as_dict()) else { return };
    let t = d.get(b"T").map(texte_pdf).unwrap_or_default();
    let nom = if parent.is_empty() { t.clone() } else if t.is_empty() { parent.to_string() } else { format!("{parent}.{t}") };
    let ft = d.get(b"FT").map(texte_pdf).unwrap_or_else(|_| ft.to_string());
    let kids: Vec<ObjectId> = match d.get(b"Kids") {
        Ok(Object::Array(k)) => k.iter().filter_map(|x| x.as_reference().ok()).collect(),
        _ => vec![],
    };
    let enfants_champs = kids.iter().any(|k| doc.get_object(*k).and_then(|o| o.as_dict()).is_ok_and(|kd| kd.has(b"T")));
    if enfants_champs {
        for k in kids {
            parcourir(doc, k, &nom, &ft, out);
        }
        return;
    }
    let valeur = d.get(b"V").map(texte_pdf).unwrap_or_default();
    let choix = match ft.as_str() {
        "Ch" => match d.get(b"Opt") {
            Ok(Object::Array(a)) => a.iter().map(|o| match o {
                Object::Array(p) => p.get(1).map(texte_pdf).unwrap_or_default(),
                o => texte_pdf(o),
            }).collect(),
            _ => vec![],
        },
        "Btn" => etats(doc, d),
        _ => vec![],
    };
    if !nom.is_empty() {
        out.push(Champ { id, nom, genre: ft, valeur, choix });
    }
}

pub fn champs(doc: &Document) -> Vec<Champ> {
    let mut out = vec![];
    let Ok(cat) = doc.catalog() else { return out };
    let Some(af) = cat.get(b"AcroForm").ok().and_then(|o| dico(doc, o)) else { return out };
    if let Ok(Object::Array(f)) = af.get(b"Fields") {
        for x in f {
            if let Ok(r) = x.as_reference() {
                parcourir(doc, r, "", "", &mut out);
            }
        }
    }
    out
}

pub fn remplir(doc: &mut Document, valeurs: &[Champ]) -> Result<(), String> {
    for c in valeurs {
        let kids: Vec<ObjectId> = match doc.get_object(c.id).and_then(|o| o.as_dict()).map(|d| d.get(b"Kids").cloned()) {
            Ok(Ok(Object::Array(k))) => k.iter().filter_map(|x| x.as_reference().ok()).collect(),
            _ => vec![],
        };
        let d = doc.get_object_mut(c.id).and_then(|o| o.as_dict_mut()).map_err(|e| e.to_string())?;
        match c.genre.as_str() {
            "Btn" => {
                let v = if c.valeur.is_empty() { "Off".to_string() } else { c.valeur.clone() };
                d.set("V", Object::Name(v.clone().into_bytes()));
                if kids.is_empty() {
                    d.set("AS", Object::Name(v.into_bytes()));
                } else {
                    for k in kids {
                        let a_cet_etat = {
                            let kd = doc.get_object(k).and_then(|o| o.as_dict()).ok().cloned();
                            kd.map(|kd| etats(doc, &kd).contains(&v)).unwrap_or(false)
                        };
                        if let Ok(kd) = doc.get_object_mut(k).and_then(|o| o.as_dict_mut()) {
                            kd.set("AS", Object::Name(if a_cet_etat { v.clone() } else { "Off".into() }.into_bytes()));
                        }
                    }
                }
            }
            _ => {
                d.set("V", chaine_pdf(&c.valeur));
                d.remove(b"AP");
                for k in kids {
                    if let Ok(kd) = doc.get_object_mut(k).and_then(|o| o.as_dict_mut()) {
                        kd.remove(b"AP");
                    }
                }
            }
        }
    }
    // demander au lecteur de PDF de redessiner les champs
    let af = doc.catalog().map_err(|e| e.to_string())?.get(b"AcroForm").cloned().map_err(|e| e.to_string())?;
    match af {
        Object::Reference(r) => {
            if let Ok(d) = doc.get_object_mut(r).and_then(|o| o.as_dict_mut()) {
                d.set("NeedAppearances", Object::Boolean(true));
            }
        }
        Object::Dictionary(mut d) => {
            d.set("NeedAppearances", Object::Boolean(true));
            let root = doc.trailer.get(b"Root").and_then(|o| o.as_reference()).map_err(|e| e.to_string())?;
            if let Ok(c) = doc.get_object_mut(root).and_then(|o| o.as_dict_mut()) {
                c.set("AcroForm", Object::Dictionary(d));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Images d'un PDF enregistrées dans un dossier : (enregistrées, ignorées).
pub fn extraire_images(doc: &Document, dossier: &Path) -> Result<(usize, usize), String> {
    std::fs::create_dir_all(dossier).map_err(|e| e.to_string())?;
    let (mut ok, mut non) = (0, 0);
    for (id, o) in &doc.objects {
        let Ok(s) = o.as_stream() else { continue };
        if s.dict.get(b"Subtype").map(texte_pdf).unwrap_or_default() != "Image" {
            continue;
        }
        let entier = |k: &[u8]| s.dict.get(k).and_then(|x| x.as_i64()).unwrap_or(0);
        let (w, h, bpc) = (entier(b"Width") as u32, entier(b"Height") as u32, entier(b"BitsPerComponent"));
        if w < 16 || h < 16 {
            continue;
        }
        let filtres: Vec<String> = match s.dict.get(b"Filter") {
            Ok(Object::Array(a)) => a.iter().map(texte_pdf).collect(),
            Ok(o) => vec![texte_pdf(o)],
            Err(_) => vec![],
        };
        let nom = dossier.join(format!("image {:04}", id.0));
        if filtres.last().is_some_and(|f| f == "DCTDecode") && filtres.len() == 1 {
            if std::fs::write(nom.with_extension("jpg"), &s.content).is_ok() {
                ok += 1;
            }
            continue;
        }
        if filtres.iter().any(|f| f == "JPXDecode") {
            if std::fs::write(nom.with_extension("jp2"), &s.content).is_ok() {
                ok += 1;
            }
            continue;
        }
        let cs = match s.dict.get(b"ColorSpace") {
            Ok(Object::Name(n)) => String::from_utf8_lossy(n).into_owned(),
            Ok(Object::Array(a)) => match (a.first().map(texte_pdf).as_deref(), a.get(1).and_then(|x| dico(doc, x).or_else(|| doc.get_object(x.as_reference().ok()?).ok()?.as_stream().ok().map(|s| s.dict.clone())))) {
                (Some("ICCBased"), Some(d)) => match d.get(b"N").and_then(|x| x.as_i64()) {
                    Ok(1) => "DeviceGray".into(),
                    Ok(3) => "DeviceRGB".into(),
                    _ => String::new(),
                },
                _ => String::new(),
            },
            _ => String::new(),
        };
        let donnees = if filtres.is_empty() { Some(s.content.clone()) } else { s.decompressed_content().ok() };
        let img = match (donnees, cs.as_str(), bpc) {
            (Some(d), "DeviceRGB", 8) if d.len() >= (w * h * 3) as usize => image::RgbImage::from_raw(w, h, d[..(w * h * 3) as usize].to_vec()).map(image::DynamicImage::ImageRgb8),
            (Some(d), "DeviceGray", 8) if d.len() >= (w * h) as usize => image::GrayImage::from_raw(w, h, d[..(w * h) as usize].to_vec()).map(image::DynamicImage::ImageLuma8),
            _ => None,
        };
        match img {
            Some(i) if i.save(nom.with_extension("png")).is_ok() => ok += 1,
            _ => non += 1,
        }
    }
    Ok((ok, non))
}

pub struct PdfPlus {
    onglet: usize,
    fichier: Option<PathBuf>,
    doc: Option<Document>,
    champs: Vec<Champ>,
    message: String,
}

impl PdfPlus {
    pub fn new() -> Self {
        PdfPlus { onglet: 0, fichier: None, doc: None, champs: vec![], message: String::new() }
    }
}

impl Outil for PdfPlus {
    fn nom(&self) -> &'static str {
        "📄 PDF : formulaire et images"
    }
    fn cat(&self) -> Cat {
        Cat::Fichiers
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("PDF : remplir un formulaire, extraire les images");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.onglet, 0, "✍ Remplir un formulaire");
            ui.selectable_value(&mut self.onglet, 1, "🖼 Extraire les images");
        });
        ui.separator();
        if ui.button("📂 Choisir un PDF").clicked() {
            if let Some(p) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file() {
                match Document::load(&p) {
                    Ok(d) => {
                        self.champs = champs(&d);
                        self.message = if self.onglet == 0 && self.champs.is_empty() { "Ce PDF n'a pas de champs à remplir (c'est peut-être un scan : imprime-le, ou écris dessus avec l'outil « Signer un PDF »).".into() } else { String::new() };
                        self.doc = Some(d);
                        self.fichier = Some(p);
                    }
                    Err(e) => self.message = format!("✖ PDF illisible : {e}"),
                }
            }
        }
        let Some(f) = self.fichier.clone() else { return };
        ui.label(RichText::new(f.display().to_string()).weak());
        if self.onglet == 0 {
            egui::ScrollArea::vertical().max_height(ui.available_height() - 80.0).show(ui, |ui| {
                egui::Grid::new("champs_pdf").num_columns(2).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
                    for c in &mut self.champs {
                        ui.label(&c.nom);
                        match c.genre.as_str() {
                            "Btn" if c.choix.len() <= 1 => {
                                let on = c.choix.first().cloned().unwrap_or("Yes".into());
                                let mut coche = c.valeur == on;
                                if ui.checkbox(&mut coche, "").changed() {
                                    c.valeur = if coche { on } else { String::new() };
                                }
                            }
                            "Btn" | "Ch" => {
                                egui::ComboBox::from_id_salt(&c.nom).selected_text(if c.valeur.is_empty() { "—" } else { &c.valeur }).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut c.valeur, String::new(), "—");
                                    for o in c.choix.clone() {
                                        ui.selectable_value(&mut c.valeur, o.clone(), o);
                                    }
                                });
                            }
                            "Sig" => {
                                ui.weak("signature (à faire avec l'outil « Signer un PDF »)");
                            }
                            _ => {
                                ui.add(egui::TextEdit::singleline(&mut c.valeur).desired_width(320.0));
                            }
                        }
                        ui.end_row();
                    }
                });
            });
            if !self.champs.is_empty() && ui.button(RichText::new("💾 Enregistrer le PDF rempli").strong()).clicked() {
                if let Some(d) = &mut self.doc {
                    let sortie = f.with_file_name(format!("{} (rempli).pdf", f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
                    self.message = match remplir(d, &self.champs).and_then(|_| d.save(&sortie).map(|_| ()).map_err(|e| e.to_string())) {
                        Ok(_) => {
                            crate::outil::ouvrir(&sortie);
                            format!("✅ Enregistré : {}", sortie.display())
                        }
                        Err(e) => format!("✖ {e}"),
                    };
                }
            }
        } else if ui.button(RichText::new("🖼 Extraire les images").strong()).clicked() {
            if let Some(d) = &self.doc {
                let dossier = f.with_file_name(format!("{} - images", f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
                self.message = match extraire_images(d, &dossier) {
                    Ok((0, 0)) => "Aucune image dans ce PDF.".into(),
                    Ok((n, k)) => {
                        crate::outil::ouvrir(&dossier);
                        format!("✅ {n} image(s) enregistrée(s){}.", if k > 0 { format!(", {k} dans un format non pris en charge") } else { String::new() })
                    }
                    Err(e) => format!("✖ {e}"),
                };
            }
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
    }
}

// ===================================================================================================
// 🔎 Chercher du texte dans des photos de documents (753)
// ===================================================================================================

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct IndexOcr {
    dossier: String,
    textes: HashMap<String, (i64, String)>,
}

pub struct RechercheOcr {
    index: Arc<Mutex<IndexOcr>>,
    en_cours: Arc<AtomicBool>,
    progres: Arc<(AtomicUsize, AtomicUsize)>,
    question: String,
}

impl RechercheOcr {
    pub fn new() -> Self {
        RechercheOcr { index: Arc::new(Mutex::new(charger("ocr_index"))), en_cours: Arc::default(), progres: Arc::default(), question: String::new() }
    }

    fn indexer(&self) {
        if self.en_cours.swap(true, Relaxed) {
            return;
        }
        let (ix, fin, pr) = (self.index.clone(), self.en_cours.clone(), self.progres.clone());
        std::thread::spawn(move || {
            let d = PathBuf::from(ix.lock().unwrap().dossier.clone());
            let mut v = vec![];
            let mut pile = vec![d];
            while let Some(x) = pile.pop() {
                for e in std::fs::read_dir(&x).into_iter().flatten().flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        pile.push(p);
                    } else if p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["jpg", "jpeg", "png", "bmp", "tif", "tiff"].contains(&e.to_lowercase().as_str())) {
                        v.push(p);
                    }
                }
            }
            pr.0.store(0, Relaxed);
            pr.1.store(v.len(), Relaxed);
            for (i, p) in v.iter().enumerate() {
                if !fin.load(Relaxed) {
                    break;
                }
                pr.0.store(i + 1, Relaxed);
                let cle = p.to_string_lossy().into_owned();
                let m = std::fs::metadata(p).and_then(|m| m.modified()).map(secondes).unwrap_or(0);
                if ix.lock().unwrap().textes.get(&cle).is_some_and(|x| x.0 == m) {
                    continue;
                }
                let t = crate::fichiers4::ocr(p).unwrap_or_default();
                let mut g = ix.lock().unwrap();
                g.textes.insert(cle, (m, t));
                if i % 20 == 0 {
                    enregistrer("ocr_index", &*g);
                }
            }
            let mut g = ix.lock().unwrap();
            g.textes.retain(|k, _| Path::new(k).exists());
            enregistrer("ocr_index", &*g);
            fin.store(false, Relaxed);
        });
    }
}

impl Outil for RechercheOcr {
    fn nom(&self) -> &'static str {
        "🔎 Chercher dans les photos de documents"
    }
    fn cat(&self) -> Cat {
        Cat::Fichiers
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Chercher du texte dans des photos de documents");
        ui.weak("Tu as pris en photo des factures, des papiers, des tableaux ? Outils lit le texte de chaque photo (une seule fois) pour que tu retrouves « assurance » ou « 2024 » en un instant. Tout reste sur ton PC.");
        let en_cours = self.en_cours.load(Relaxed);
        ui.horizontal(|ui| {
            let d = self.index.lock().unwrap().dossier.clone();
            if ui.add_enabled(!en_cours, egui::Button::new("📂 Dossier des photos")).clicked() {
                if let Some(x) = rfd::FileDialog::new().pick_folder() {
                    let mut g = self.index.lock().unwrap();
                    g.dossier = x.to_string_lossy().into_owned();
                    enregistrer("ocr_index", &*g);
                    drop(g);
                    self.indexer();
                }
            }
            ui.label(if d.is_empty() { "aucun".into() } else { d.clone() });
            if !d.is_empty() && !en_cours && ui.button("🔄 Relire les nouvelles photos").clicked() {
                self.indexer();
            }
        });
        if en_cours {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("Lecture des photos : {}/{} (la première fois peut être longue)", self.progres.0.load(Relaxed), self.progres.1.load(Relaxed)));
                if ui.small_button("⏹").clicked() {
                    self.en_cours.store(false, Relaxed);
                }
            });
            ui.ctx().request_repaint_after(Duration::from_millis(400));
        }
        ui.add(egui::TextEdit::singleline(&mut self.question).hint_text("🔍 mots à chercher…").desired_width(f32::INFINITY));
        let mots: Vec<String> = simplifier(&self.question).split_whitespace().map(String::from).collect();
        let g = self.index.lock().unwrap();
        ui.label(format!("{} photo(s) lue(s), dont {} avec du texte.", g.textes.len(), g.textes.values().filter(|x| !x.1.trim().is_empty()).count()));
        if mots.is_empty() {
            return;
        }
        let mut res: Vec<(&String, &String)> = g.textes.iter().filter(|(_, (_, t))| {
            let s = simplifier(t);
            mots.iter().all(|m| s.contains(m.as_str()))
        }).map(|(k, (_, t))| (k, t)).collect();
        res.sort();
        ui.label(RichText::new(format!("{} résultat(s)", res.len())).strong());
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (p, t) in res.iter().take(200) {
                ui.horizontal(|ui| {
                    if ui.button("👁").on_hover_text("Ouvrir").clicked() {
                        crate::outil::ouvrir(Path::new(p.as_str()));
                    }
                    ui.label(RichText::new(Path::new(p.as_str()).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).strong());
                });
                let s = simplifier(t);
                let i = s.find(mots[0].as_str()).unwrap_or(0);
                let chars: Vec<char> = t.chars().collect();
                let ci = s[..i].chars().count();
                let extrait: String = chars[ci.saturating_sub(60)..(ci + 100).min(chars.len())].iter().collect();
                ui.label(RichText::new(format!("…{}…", extrait.replace('\n', " "))).weak());
                ui.add_space(4.0);
            }
        });
    }
}

// ===================================================================================================
// 📦 Archiver les vieux fichiers (754)
// ===================================================================================================

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct ReglagesArchive {
    source: String,
    dest: String,
    mois: u32,
    min_mo: f32,
}

impl Default for ReglagesArchive {
    fn default() -> Self {
        ReglagesArchive { source: String::new(), dest: String::new(), mois: 24, min_mo: 0.0 }
    }
}

struct Vieux {
    chemin: PathBuf,
    taille: u64,
    modif: i64,
    coche: bool,
}

pub struct Archiver {
    r: ReglagesArchive,
    liste: Arc<Mutex<Vec<Vieux>>>,
    en_cours: Arc<AtomicBool>,
    progres: Arc<(AtomicUsize, AtomicUsize)>,
    message: Arc<Mutex<String>>,
}

fn lecteur(p: &str) -> String {
    p.get(..2).unwrap_or("").to_uppercase()
}

impl Archiver {
    pub fn new() -> Self {
        Archiver { r: charger("archiver"), liste: Arc::default(), en_cours: Arc::default(), progres: Arc::default(), message: Arc::default() }
    }

    fn chercher(&self) {
        self.en_cours.store(true, Relaxed);
        let (r, l, fin, msg) = (self.r.clone(), self.liste.clone(), self.en_cours.clone(), self.message.clone());
        std::thread::spawn(move || {
            let limite = secondes(SystemTime::now()) - r.mois as i64 * 30 * 86400;
            let min = (r.min_mo * 1_048_576.0) as u64;
            let mut v = vec![];
            let mut pile = vec![PathBuf::from(&r.source)];
            while let Some(x) = pile.pop() {
                for e in std::fs::read_dir(&x).into_iter().flatten().flatten() {
                    let p = e.path();
                    let n = e.file_name().to_string_lossy().into_owned();
                    if n.starts_with('.') || n.starts_with("~$") || n.eq_ignore_ascii_case("desktop.ini") {
                        continue;
                    }
                    let Ok(m) = e.metadata() else { continue };
                    if m.is_dir() {
                        pile.push(p);
                    } else {
                        let t = m.modified().map(secondes).unwrap_or(i64::MAX);
                        if t < limite && m.len() >= min {
                            v.push(Vieux { chemin: p, taille: m.len(), modif: t, coche: true });
                        }
                    }
                }
            }
            v.sort_by(|a, b| b.taille.cmp(&a.taille));
            *msg.lock().unwrap() = String::new();
            *l.lock().unwrap() = v;
            fin.store(false, Relaxed);
        });
    }

    fn deplacer(&self) {
        self.en_cours.store(true, Relaxed);
        let (r, l, fin, pr, msg) = (self.r.clone(), self.liste.clone(), self.en_cours.clone(), self.progres.clone(), self.message.clone());
        std::thread::spawn(move || {
            let choisis: Vec<(PathBuf, u64)> = l.lock().unwrap().iter().filter(|v| v.coche).map(|v| (v.chemin.clone(), v.taille)).collect();
            let racine = PathBuf::from(&r.dest).join("Archives Outils");
            let src = PathBuf::from(&r.source);
            let nom_src = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or("dossier".into());
            pr.0.store(0, Relaxed);
            pr.1.store(choisis.len(), Relaxed);
            let (mut ok, mut gagne, mut erreurs) = (0, 0u64, 0);
            let mut journal = String::new();
            for (i, (p, t)) in choisis.iter().enumerate() {
                pr.0.store(i + 1, Relaxed);
                let rel = p.strip_prefix(&src).unwrap_or(p);
                let cible = racine.join(&nom_src).join(rel);
                let r = (|| -> Result<(), String> {
                    std::fs::create_dir_all(cible.parent().ok_or("?")?).map_err(|e| e.to_string())?;
                    let n = std::fs::copy(p, &cible).map_err(|e| e.to_string())?;
                    if n != *t {
                        let _ = std::fs::remove_file(&cible);
                        return Err("copie incomplète".into());
                    }
                    if let Ok(m) = std::fs::metadata(p).and_then(|m| m.modified()) {
                        if let Ok(f) = std::fs::File::options().write(true).open(&cible) {
                            let _ = f.set_modified(m);
                        }
                    }
                    std::fs::remove_file(p).map_err(|e| e.to_string())
                })();
                match r {
                    Ok(_) => {
                        ok += 1;
                        gagne += t;
                        journal.push_str(&format!("{}\t{}\n", p.display(), cible.display()));
                    }
                    Err(_) => erreurs += 1,
                }
            }
            if !journal.is_empty() {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(racine.join("liste des fichiers archivés.txt")) {
                    let _ = f.write_all(journal.as_bytes());
                }
            }
            l.lock().unwrap().retain(|v| !v.coche);
            *msg.lock().unwrap() = format!("✅ {ok} fichier(s) archivé(s), {} libérés sur le PC.{}", taille(gagne), if erreurs > 0 { format!(" {erreurs} fichier(s) laissés en place (ouverts ou protégés).") } else { String::new() });
            fin.store(false, Relaxed);
        });
    }
}

impl Outil for Archiver {
    fn nom(&self) -> &'static str {
        "📦 Archiver les vieux fichiers"
    }
    fn cat(&self) -> Cat {
        Cat::Fichiers
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Archiver les vieux fichiers");
        ui.weak("Les fichiers que tu n'as pas touchés depuis longtemps partent sur un disque externe pour libérer ton PC. Chaque fichier est copié, vérifié, puis seulement effacé du PC. Une liste est gardée sur le disque.");
        let avant = self.r.clone();
        let en_cours = self.en_cours.load(Relaxed);
        egui::Grid::new("archiver").num_columns(3).show(ui, |ui| {
            ui.label("Dossier à trier");
            ui.label(if self.r.source.is_empty() { "—" } else { &self.r.source });
            if ui.add_enabled(!en_cours, egui::Button::new("📂")).clicked() {
                if let Some(d) = rfd::FileDialog::new().pick_folder() {
                    self.r.source = d.to_string_lossy().into_owned();
                }
            }
            ui.end_row();
            ui.label("Disque externe");
            ui.label(if self.r.dest.is_empty() { "—" } else { &self.r.dest });
            if ui.add_enabled(!en_cours, egui::Button::new("📂")).clicked() {
                if let Some(d) = rfd::FileDialog::new().pick_folder() {
                    self.r.dest = d.to_string_lossy().into_owned();
                }
            }
            ui.end_row();
        });
        crate::outil::curseur(ui, egui::Slider::new(&mut self.r.mois, 3..=120).text("mois sans modification"));
        crate::outil::curseur(ui, egui::Slider::new(&mut self.r.min_mo, 0.0..=500.0).logarithmic(true).text("Mo minimum par fichier"));
        let meme = !self.r.source.is_empty() && lecteur(&self.r.source) == lecteur(&self.r.dest);
        if meme {
            ui.colored_label(Color32::from_rgb(240, 160, 60), "⚠ Le disque choisi est le même que celui du dossier : ça ne libérera pas de place. Choisis une clé USB ou un disque externe.");
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(!en_cours && !self.r.source.is_empty(), egui::Button::new("🔍 Chercher les vieux fichiers")).clicked() {
                self.chercher();
            }
            if en_cours {
                ui.spinner();
                let (a, b) = (self.progres.0.load(Relaxed), self.progres.1.load(Relaxed));
                if b > 0 {
                    ui.label(format!("{a}/{b}"));
                }
                ui.ctx().request_repaint_after(Duration::from_millis(300));
            }
        });
        let m = self.message.lock().unwrap().clone();
        if !m.is_empty() {
            ui.label(m);
        }
        let mut l = self.liste.lock().unwrap();
        if !l.is_empty() {
            let (n, t): (usize, u64) = l.iter().filter(|v| v.coche).fold((0, 0), |a, v| (a.0 + 1, a.1 + v.taille));
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} fichier(s) trouvés, {n} cochés ({})", l.len(), taille(t))).strong());
                if ui.small_button("Tout cocher").clicked() {
                    l.iter_mut().for_each(|v| v.coche = true);
                }
                if ui.small_button("Tout décocher").clicked() {
                    l.iter_mut().for_each(|v| v.coche = false);
                }
            });
            let pret = n > 0 && !self.r.dest.is_empty() && !meme && !en_cours;
            if ui.add_enabled(pret, egui::Button::new(RichText::new(format!("📦 Archiver {n} fichier(s) sur le disque externe")).strong())).clicked() {
                drop(l);
                self.deplacer();
                if self.r != avant {
                    enregistrer("archiver", &self.r);
                }
                return;
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                for v in l.iter_mut().take(500) {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut v.coche, "");
                        ui.label(taille(v.taille));
                        ui.label(RichText::new(date_lisible(v.modif)[..10].to_string()).weak());
                        ui.label(v.chemin.strip_prefix(&self.r.source).unwrap_or(&v.chemin).display().to_string());
                    });
                }
            });
        }
        if self.r != avant {
            enregistrer("archiver", &self.r);
        }
    }
}

// ===================================================================================================
// 🕰 Versions des fichiers (757)
// ===================================================================================================

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct ReglagesVersions {
    suivis: Vec<String>,
    max: usize,
}

impl Default for ReglagesVersions {
    fn default() -> Self {
        ReglagesVersions { suivis: vec![], max: 30 }
    }
}

fn dossier_versions() -> PathBuf {
    base().join("versions")
}

fn cle_chemin(p: &Path) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(p.to_string_lossy().to_lowercase().as_bytes());
    h.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Garde une copie datée du fichier, et seulement les `max` plus récentes.
fn garder_version(p: &Path, max: usize) -> Option<PathBuf> {
    let d = dossier_versions().join(cle_chemin(p));
    std::fs::create_dir_all(&d).ok()?;
    let _ = std::fs::write(d.join("chemin.txt"), p.to_string_lossy().as_bytes());
    let t = secondes(SystemTime::now()) + crate::pressepapiers::decalage();
    let (a, m, j) = crate::pressepapiers::civil(t.div_euclid(86400));
    let r = t.rem_euclid(86400);
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let cible = d.join(format!("{a:04}{m:02}{j:02}-{:02}{:02}{:02}{ext}", r / 3600, r / 60 % 60, r % 60));
    std::fs::copy(p, &cible).ok()?;
    let mut v = versions_de(&d);
    while v.len() > max {
        let _ = std::fs::remove_file(v.remove(0).0);
    }
    Some(cible)
}

/// Versions d'un dossier de sauvegarde, de la plus ancienne à la plus récente.
fn versions_de(d: &Path) -> Vec<(PathBuf, u64)> {
    let mut v: Vec<(PathBuf, u64)> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n != "chemin.txt")).map(|p| {
        let t = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        (p, t)
    }).collect();
    v.sort();
    v
}

fn date_version(p: &Path) -> String {
    let n = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    if n.len() >= 15 {
        format!("{}/{}/{} à {}:{}:{}", &n[6..8], &n[4..6], &n[0..4], &n[9..11], &n[11..13], &n[13..15])
    } else {
        n
    }
}

fn fichiers_suivis(s: &str) -> Vec<PathBuf> {
    let p = PathBuf::from(s);
    if p.is_file() {
        return vec![p];
    }
    let mut v = vec![];
    let mut pile = vec![p];
    while let Some(x) = pile.pop() {
        for e in std::fs::read_dir(&x).into_iter().flatten().flatten() {
            let p = e.path();
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with('.') || n.starts_with("~$") || n.ends_with(".tmp") {
                continue;
            }
            if p.is_dir() {
                pile.push(p);
            } else if e.metadata().is_ok_and(|m| m.len() < 50_000_000) {
                v.push(p);
                if v.len() > 2000 {
                    return v;
                }
            }
        }
    }
    v
}

pub struct Versions {
    r: Arc<Mutex<ReglagesVersions>>,
    choisi: Option<PathBuf>,
    message: String,
}

impl Versions {
    pub fn new() -> Self {
        let r: Arc<Mutex<ReglagesVersions>> = Arc::new(Mutex::new(charger("versions_fichiers")));
        let r2 = r.clone();
        std::thread::spawn(move || {
            let mut connus: HashMap<PathBuf, (i64, u64)> = HashMap::new();
            loop {
                let c = r2.lock().unwrap().clone();
                for s in &c.suivis {
                    for p in fichiers_suivis(s) {
                        let Ok(m) = std::fs::metadata(&p) else { continue };
                        let etat = (m.modified().map(secondes).unwrap_or(0), m.len());
                        // première fois : une copie de départ ; ensuite : à chaque changement, une fois le fichier stable depuis 30 s
                        let change = match connus.get(&p) {
                            Some(a) => *a != etat,
                            None => !dossier_versions().join(cle_chemin(&p)).is_dir(),
                        };
                        if !change {
                            connus.insert(p, etat);
                        } else if secondes(SystemTime::now()) - etat.0 > 30 {
                            garder_version(&p, c.max.max(2));
                            connus.insert(p, etat);
                        }
                    }
                }
                std::thread::sleep(Duration::from_secs(60));
            }
        });
        Versions { r, choisi: None, message: String::new() }
    }
}

impl Outil for Versions {
    fn nom(&self) -> &'static str {
        "🕰 Versions des fichiers"
    }
    fn cat(&self) -> Cat {
        Cat::Fichiers
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Versions des fichiers");
        ui.weak("Choisis des fichiers ou des dossiers importants (un devoir, un CV, une sauvegarde de jeu…) : à chaque modification, Outils garde une copie datée. Tu peux revenir en arrière si tu as tout cassé ou effacé un paragraphe.");
        let mut r = self.r.lock().unwrap();
        let avant = r.clone();
        ui.horizontal(|ui| {
            if ui.button("📄 Suivre un fichier").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() {
                    r.suivis.push(p.to_string_lossy().into_owned());
                }
            }
            if ui.button("📁 Suivre un dossier").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                    r.suivis.push(p.to_string_lossy().into_owned());
                }
            }
            crate::outil::curseur(ui, egui::Slider::new(&mut r.max, 5..=200).text("versions gardées par fichier"));
        });
        let mut enlever = None;
        for (i, s) in r.suivis.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.small_button("✖").on_hover_text("Ne plus suivre (les versions déjà gardées restent)").clicked() {
                    enlever = Some(i);
                }
                ui.label(if Path::new(s).is_dir() { format!("📁 {s}") } else { format!("📄 {s}") });
            });
        }
        if let Some(i) = enlever {
            r.suivis.remove(i);
        }
        if *r != avant {
            enregistrer("versions_fichiers", &*r);
        }
        let max = r.max;
        drop(r);
        ui.weak("Une copie est faite dans la minute qui suit chaque enregistrement.");
        ui.separator();
        let mut tous: Vec<(PathBuf, PathBuf, usize)> = std::fs::read_dir(dossier_versions()).into_iter().flatten().flatten().filter_map(|e| {
            let d = e.path();
            let c = std::fs::read_to_string(d.join("chemin.txt")).ok()?;
            let n = versions_de(&d).len();
            Some((PathBuf::from(c), d, n))
        }).collect();
        tous.sort();
        if tous.is_empty() {
            ui.label("Pas encore de versions gardées.");
            return;
        }
        ui.columns(2, |c| {
            egui::ScrollArea::vertical().id_salt("fichiers_versions").show(&mut c[0], |ui| {
                for (p, d, n) in &tous {
                    let nom = format!("{} ({n})", p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default());
                    if ui.selectable_label(self.choisi.as_ref() == Some(d), nom).on_hover_text(p.display().to_string()).clicked() {
                        self.choisi = Some(d.clone());
                        self.message.clear();
                    }
                }
            });
            let ui = &mut c[1];
            let Some(d) = self.choisi.clone() else {
                ui.label("← choisis un fichier");
                return;
            };
            let Some((orig, _, _)) = tous.iter().find(|x| x.1 == d) else { return };
            ui.label(RichText::new(orig.display().to_string()).strong());
            if !orig.exists() {
                ui.colored_label(Color32::from_rgb(240, 160, 60), "Ce fichier a été effacé ou déplacé : restaure une version pour le récupérer.");
            }
            if !self.message.is_empty() {
                ui.label(&self.message);
            }
            egui::ScrollArea::vertical().id_salt("liste_versions").show(ui, |ui| {
                for (v, t) in versions_de(&d).iter().rev() {
                    ui.horizontal(|ui| {
                        ui.label(date_version(v));
                        ui.label(RichText::new(taille(*t)).weak());
                        if ui.small_button("👁 Ouvrir").clicked() {
                            crate::outil::ouvrir(v);
                        }
                        if ui.small_button("↩ Restaurer").on_hover_text("Le fichier actuel est d'abord gardé comme version.").clicked() {
                            if orig.exists() {
                                garder_version(orig, max + 1);
                            }
                            if let Some(p) = orig.parent() {
                                let _ = std::fs::create_dir_all(p);
                            }
                            self.message = match std::fs::copy(v, orig) {
                                Ok(_) => format!("✅ Version du {} remise en place.", date_version(v)),
                                Err(e) => format!("✖ {e} (le fichier est peut-être ouvert dans un programme)"),
                            };
                        }
                        if ui.small_button("💾 Enregistrer sous…").clicked() {
                            if let Some(s) = rfd::FileDialog::new().set_file_name(orig.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).save_file() {
                                self.message = match std::fs::copy(v, &s) {
                                    Ok(_) => format!("✅ Copié dans {}", s.display()),
                                    Err(e) => format!("✖ {e}"),
                                };
                            }
                        }
                    });
                }
            });
        });
    }
}

// ===================================================================================================
// 👁 Aperçu de n'importe quel fichier (761)
// ===================================================================================================

enum Contenu {
    Rien,
    Image(egui::TextureHandle, String),
    Texte(String),
    Liste(Vec<String>),
    Son(crate::fichiers4::Infos, Option<egui::TextureHandle>),
    Hexa(String),
    Erreur(String),
}

fn hexa(b: &[u8]) -> String {
    b.chunks(16).enumerate().map(|(i, c)| {
        let h: String = c.iter().map(|x| format!("{x:02X} ")).collect();
        let a: String = c.iter().map(|x| if x.is_ascii_graphic() || *x == b' ' { *x as char } else { '·' }).collect();
        format!("{:06X}  {h:<48} {a}\n", i * 16)
    }).collect()
}

/// Texte d'un document Word (.docx) : le contenu de word/document.xml sans les balises.
fn texte_docx(p: &Path) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(p).ok()?).ok()?;
    let mut x = String::new();
    std::io::Read::read_to_string(&mut z.by_name("word/document.xml").ok()?, &mut x).ok()?;
    let x = x.replace("</w:p>", "\n").replace("<w:tab/>", "\t");
    let re = regex::Regex::new("<[^>]+>").ok()?;
    Some(re.replace_all(&x, "").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'"))
}

fn page_pdf(pdf: &Path) -> Result<Vec<u8>, String> {
    use windows::core::HSTRING;
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
    use windows::Storage::StorageFile;
    let e = |x: windows::core::Error| x.message();
    let chemin = std::fs::canonicalize(pdf).map_err(|x| x.to_string())?.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let f = StorageFile::GetFileFromPathAsync(&HSTRING::from(chemin)).map_err(e)?.get().map_err(e)?;
    let doc = PdfDocument::LoadFromFileAsync(&f).map_err(e)?.get().map_err(|_| "PDF illisible (protégé par mot de passe ?)".to_string())?;
    let page = doc.GetPage(0).map_err(e)?;
    let flux = InMemoryRandomAccessStream::new().map_err(e)?;
    let opt = PdfPageRenderOptions::new().map_err(e)?;
    opt.SetDestinationWidth(1000).map_err(e)?;
    page.RenderWithOptionsToStreamAsync(&flux, &opt).map_err(e)?.get().map_err(e)?;
    let t = flux.Size().map_err(e)? as u32;
    let lect = DataReader::CreateDataReader(&flux.GetInputStreamAt(0).map_err(e)?).map_err(e)?;
    lect.LoadAsync(t).map_err(e)?.get().map_err(e)?;
    let mut b = vec![0u8; t as usize];
    lect.ReadBytes(&mut b).map_err(e)?;
    Ok(b)
}

fn image_video(p: &Path) -> Result<Vec<u8>, String> {
    let sortie = std::env::temp_dir().join("outils_apercu_video.png");
    let mut c = crate::createur::ffmpeg()?;
    let o = c.args(["-y", "-ss", "1", "-i"]).arg(p).args(["-frames:v", "1", "-vf", "scale=960:-2"]).arg(&sortie).output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        return Err("Vidéo illisible".into());
    }
    std::fs::read(&sortie).map_err(|e| e.to_string())
}

pub struct Apercu {
    fichier: Option<PathBuf>,
    infos: String,
    contenu: Contenu,
    attente: Arc<Mutex<Option<Result<(Vec<u8>, String), String>>>>,
    son: Option<(rodio::OutputStream, rodio::Sink)>,
}

impl Apercu {
    pub fn new() -> Self {
        Apercu { fichier: None, infos: String::new(), contenu: Contenu::Rien, attente: Arc::default(), son: None }
    }

    fn ouvrir(&mut self, ctx: &egui::Context, p: PathBuf) {
        self.son = None;
        let m = std::fs::metadata(&p).ok();
        let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        self.infos = format!("{} · modifié le {}", m.as_ref().map(|m| taille(m.len())).unwrap_or_default(), m.as_ref().and_then(|m| m.modified().ok()).map(|t| date_lisible(secondes(t))).unwrap_or_default());
        let texture = |img: &image::RgbaImage, n: &str| ctx.load_texture(n, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR);
        let debut: Vec<u8> = std::fs::File::open(&p).ok().map(|f| {
            let mut b = vec![];
            let _ = std::io::Read::read_to_end(&mut std::io::Read::take(f, 300_000), &mut b);
            b
        }).unwrap_or_default();
        self.contenu = match ext.as_str() {
            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" | "ico" | "tif" | "tiff" => match image::open(&p) {
                Ok(i) => {
                    let d = format!("{} × {} pixels{}", i.width(), i.height(), crate::images::date_exif(&p).map(|d| format!(" · photo du {}", &d[..10])).unwrap_or_default());
                    let i = i.thumbnail(1600, 1600).to_rgba8();
                    Contenu::Image(texture(&i, "apercu"), d)
                }
                Err(e) => Contenu::Erreur(e.to_string()),
            },
            "mp3" | "flac" | "ogg" | "opus" | "m4a" | "wav" | "aac" => {
                let i = crate::fichiers4::lire_infos(&p);
                let poch = i.pochette.as_ref().and_then(|b| image::load_from_memory(b).ok()).map(|x| texture(&x.thumbnail(300, 300).to_rgba8(), "pochette"));
                Contenu::Son(i, poch)
            }
            "pdf" | "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" => {
                *self.attente.lock().unwrap() = None;
                let (a, p2, pdf) = (self.attente.clone(), p.clone(), ext == "pdf");
                std::thread::spawn(move || {
                    let r = if pdf {
                        let n = Document::load(&p2).map(|d| d.get_pages().len()).unwrap_or(0);
                        page_pdf(&p2).map(|b| (b, format!("{n} page(s) · page 1")))
                    } else {
                        image_video(&p2).map(|b| (b, "image à 1 seconde".to_string()))
                    };
                    *a.lock().unwrap() = Some(r);
                });
                Contenu::Rien
            }
            "zip" | "jar" | "apk" | "xlsx" | "pptx" | "odt" | "ods" | "epub" => match std::fs::File::open(&p).ok().and_then(|f| zip::ZipArchive::new(f).ok()) {
                Some(mut z) => Contenu::Liste((0..z.len().min(2000)).filter_map(|i| z.by_index(i).ok().map(|f| format!("{}  ({})", f.name(), taille(f.size())))).collect()),
                None => Contenu::Erreur("Archive illisible".into()),
            },
            "docx" => texte_docx(&p).map(Contenu::Texte).unwrap_or(Contenu::Erreur("Document illisible".into())),
            "json" => Contenu::Texte(serde_json::from_slice::<serde_json::Value>(&std::fs::read(&p).unwrap_or_default()).ok().and_then(|v| serde_json::to_string_pretty(&v).ok()).unwrap_or_else(|| String::from_utf8_lossy(&debut).into_owned())),
            _ => match std::str::from_utf8(&debut) {
                Ok(t) if !debut.is_empty() && !t.contains('\0') => Contenu::Texte(t.to_string()),
                Err(e) if e.valid_up_to() > debut.len().saturating_sub(4) && e.valid_up_to() > 0 => Contenu::Texte(String::from_utf8_lossy(&debut).into_owned()),
                _ => {
                    let latin = debut.iter().take(4096).filter(|b| b.is_ascii_graphic() || b" \r\n\t".contains(b) || **b >= 0xC0).count() as f32 / debut.len().clamp(1, 4096) as f32;
                    if latin > 0.95 { Contenu::Texte(debut.iter().map(|b| *b as char).collect()) } else { Contenu::Hexa(hexa(&debut[..debut.len().min(2048)])) }
                }
            },
        };
        self.fichier = Some(p);
    }
}

impl Outil for Apercu {
    fn nom(&self) -> &'static str {
        "👁 Aperçu de n'importe quel fichier"
    }
    fn cat(&self) -> Cat {
        Cat::Fichiers
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Aperçu de n'importe quel fichier");
        ui.horizontal(|ui| {
            if ui.button("📂 Choisir un fichier").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() {
                    self.ouvrir(ui.ctx(), p);
                }
            }
            ui.weak("… ou glisse un fichier sur cette fenêtre. Images, textes, PDF, vidéos, musiques, documents Word, archives ZIP, et les autres en hexadécimal.");
        });
        if let Some(p) = ui.ctx().input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.ouvrir(ui.ctx(), p);
        }
        let Some(f) = self.fichier.clone() else { return };
        ui.horizontal(|ui| {
            ui.label(RichText::new(f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).strong());
            ui.label(RichText::new(&self.infos).weak());
            if ui.small_button("Ouvrir avec le programme habituel").clicked() {
                crate::outil::ouvrir(&f);
            }
        });
        ui.separator();
        if let Some(r) = self.attente.lock().unwrap().take() {
            self.contenu = match r.and_then(|(b, d)| image::load_from_memory(&b).map(|i| (i, d)).map_err(|e| e.to_string())) {
                Ok((i, d)) => {
                    let i = i.to_rgba8();
                    Contenu::Image(ui.ctx().load_texture("apercu", egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()), egui::TextureOptions::LINEAR), d)
                }
                Err(e) => Contenu::Erreur(e),
            };
        }
        match &self.contenu {
            Contenu::Rien => {
                ui.spinner();
                ui.ctx().request_repaint_after(Duration::from_millis(200));
            }
            Contenu::Image(t, d) => {
                ui.label(d);
                let s = t.size_vec2();
                let l = ui.available_width().min(s.x);
                let h = (l * s.y / s.x).min(ui.available_height());
                ui.image(egui::load::SizedTexture::new(t.id(), Vec2::new(h * s.x / s.y, h)));
            }
            Contenu::Texte(t) => {
                egui::ScrollArea::both().show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(t.as_str()).monospace()).wrap_mode(egui::TextWrapMode::Extend));
                });
            }
            Contenu::Liste(v) => {
                ui.label(format!("{} élément(s) dans l'archive", v.len()));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for l in v {
                        ui.monospace(l);
                    }
                });
            }
            Contenu::Son(i, poch) => {
                ui.horizontal(|ui| {
                    if let Some(t) = poch {
                        ui.image(egui::load::SizedTexture::new(t.id(), Vec2::splat(160.0)));
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&i.titre).size(20.0).strong());
                        ui.label(format!("{} · {}", i.artiste, i.album));
                        ui.label(format!("{} min {:02} s {}", i.duree / 60, i.duree % 60, if i.annee.is_empty() { String::new() } else { format!("· {}", i.annee) }));
                        if self.son.is_none() {
                            if ui.button("▶ Écouter").clicked() {
                                if let Ok((s, h)) = rodio::OutputStream::try_default() {
                                    if let (Ok(sink), Ok(fi)) = (rodio::Sink::try_new(&h), std::fs::File::open(&f)) {
                                        if let Ok(d) = rodio::Decoder::new(std::io::BufReader::new(fi)) {
                                            sink.append(d);
                                            self.son = Some((s, sink));
                                        }
                                    }
                                }
                            }
                        } else if ui.button("⏹ Arrêter").clicked() {
                            self.son = None;
                        }
                    });
                });
            }
            Contenu::Hexa(h) => {
                ui.label("Fichier binaire : voici ses premiers octets.");
                egui::ScrollArea::both().show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(h.as_str()).monospace()).wrap_mode(egui::TextWrapMode::Extend));
                });
            }
            Contenu::Erreur(e) => {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utilitaires() {
        assert_eq!(simplifier("Électricité Été"), "electricite ete");
        assert!(hexa(b"AB\0").starts_with("000000  41 42 00"));
        match chaine_pdf("é") {
            Object::String(b, _) => assert_eq!(b, vec![0xfe, 0xff, 0x00, 0xe9]),
            _ => panic!(),
        }
        assert_eq!(texte_pdf(&chaine_pdf("Zoé")), "Zoé");
        assert_eq!(date_version(Path::new("20261202-140501.docx")), "02/12/2026 à 14:05:01");
    }
}
