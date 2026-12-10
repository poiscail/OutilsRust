//! Bourse pour de faux : 10 000 € virtuels à placer sur de vraies actions, aux vrais prix (Yahoo
//! Finance), pour apprendre sans rien risquer. Classement entre amis avec un code à partager.
use crate::outil::{charger, enregistrer, Cat, Outil};
use base64::Engine;
use eframe::egui::{self, Color32, Pos2, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const DEPART: f64 = 10_000.0;

/// Actions proposées d'office : (symbole Yahoo, nom, rubrique).
pub const POPULAIRES: [(&str, &str, &str); 38] = [
    ("MC.PA", "LVMH", "🇫🇷 France"), ("OR.PA", "L'Oréal", "🇫🇷 France"), ("RMS.PA", "Hermès", "🇫🇷 France"), ("TTE.PA", "TotalEnergies", "🇫🇷 France"),
    ("AIR.PA", "Airbus", "🇫🇷 France"), ("SAN.PA", "Sanofi", "🇫🇷 France"), ("BNP.PA", "BNP Paribas", "🇫🇷 France"), ("SU.PA", "Schneider Electric", "🇫🇷 France"),
    ("AI.PA", "Air Liquide", "🇫🇷 France"), ("RNO.PA", "Renault", "🇫🇷 France"), ("STLAP.PA", "Stellantis", "🇫🇷 France"), ("ORA.PA", "Orange", "🇫🇷 France"),
    ("CA.PA", "Carrefour", "🇫🇷 France"), ("DSY.PA", "Dassault Systèmes", "🇫🇷 France"), ("ENGI.PA", "Engie", "🇫🇷 France"), ("VIE.PA", "Veolia", "🇫🇷 France"),
    ("AAPL", "Apple", "🇺🇸 États-Unis"), ("MSFT", "Microsoft", "🇺🇸 États-Unis"), ("NVDA", "Nvidia", "🇺🇸 États-Unis"), ("GOOGL", "Alphabet (Google)", "🇺🇸 États-Unis"),
    ("AMZN", "Amazon", "🇺🇸 États-Unis"), ("META", "Meta (Facebook)", "🇺🇸 États-Unis"), ("TSLA", "Tesla", "🇺🇸 États-Unis"), ("NFLX", "Netflix", "🇺🇸 États-Unis"),
    ("DIS", "Disney", "🇺🇸 États-Unis"), ("NKE", "Nike", "🇺🇸 États-Unis"), ("KO", "Coca-Cola", "🇺🇸 États-Unis"), ("MCD", "McDonald's", "🇺🇸 États-Unis"),
    ("UBI.PA", "Ubisoft", "🎮 Jeux vidéo"), ("NTDOY", "Nintendo", "🎮 Jeux vidéo"), ("SONY", "Sony (PlayStation)", "🎮 Jeux vidéo"), ("EA", "Electronic Arts", "🎮 Jeux vidéo"),
    ("TTWO", "Take-Two (GTA)", "🎮 Jeux vidéo"), ("RBLX", "Roblox", "🎮 Jeux vidéo"), ("BTC-EUR", "Bitcoin", "🪙 Cryptomonnaies"), ("ETH-EUR", "Ethereum", "🪙 Cryptomonnaies"),
    ("SOL-EUR", "Solana", "🪙 Cryptomonnaies"), ("CW8.PA", "Tracker MSCI World (le monde entier)", "📦 Fonds"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cours {
    pub nom: String,
    pub prix: f64,
    pub veille: f64,
    pub devise: String,
    /// cryptomonnaie : on peut en acheter des morceaux
    pub fractionnable: bool,
    pub historique: Vec<f64>,
}

impl Cours {
    pub fn variation(&self) -> f64 {
        if self.veille > 0.0 { (self.prix / self.veille - 1.0) * 100.0 } else { 0.0 }
    }
}

/// Lit la réponse « chart » de Yahoo Finance.
pub fn lire_cours(j: &serde_json::Value) -> Option<Cours> {
    let r = &j["chart"]["result"][0];
    let m = &r["meta"];
    let historique: Vec<f64> = r["indicators"]["quote"][0]["close"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default();
    let prix = m["regularMarketPrice"].as_f64().or(historique.last().copied())?;
    Some(Cours {
        nom: m["longName"].as_str().or(m["shortName"].as_str()).unwrap_or("").to_string(),
        prix,
        veille: m["chartPreviousClose"].as_f64().or(m["previousClose"].as_f64()).unwrap_or(prix),
        devise: m["currency"].as_str().unwrap_or("EUR").to_string(),
        fractionnable: m["instrumentType"].as_str() == Some("CRYPTOCURRENCY"),
        historique,
    })
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36").build()
}

pub fn telecharger_cours(symbole: &str) -> Result<Cours, String> {
    let j: serde_json::Value = agent().get(&format!("https://query1.finance.yahoo.com/v8/finance/chart/{symbole}")).query("range", "1mo").query("interval", "1d").call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
    lire_cours(&j).ok_or_else(|| "cours introuvable".into())
}

/// Combien d'euros vaut une unité de cette devise.
pub fn taux_euro(devise: &str, cache: &Mutex<HashMap<String, (f64, Instant)>>) -> f64 {
    let (d, div) = match devise {
        "EUR" | "" => return 1.0,
        "GBp" | "GBX" => ("GBP", 100.0),
        x => (x, 1.0),
    };
    if let Some((t, quand)) = cache.lock().unwrap().get(d) {
        if quand.elapsed() < Duration::from_secs(3600) {
            return t / div;
        }
    }
    let t = telecharger_cours(&format!("{d}EUR=X")).map(|c| c.prix).unwrap_or(if d == "USD" { 0.92 } else { 1.0 });
    cache.lock().unwrap().insert(d.to_string(), (t, Instant::now()));
    t / div
}

pub fn rechercher(q: &str) -> Vec<(String, String, String)> {
    let Ok(r) = agent().get("https://query1.finance.yahoo.com/v1/finance/search").query("q", q).query("quotesCount", "10").query("newsCount", "0").call() else { return vec![] };
    let j: serde_json::Value = r.into_json().unwrap_or_default();
    j["quotes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|x| matches!(x["quoteType"].as_str(), Some("EQUITY" | "ETF" | "CRYPTOCURRENCY")))
        .filter_map(|x| Some((x["symbol"].as_str()?.to_string(), x["longname"].as_str().or(x["shortname"].as_str())?.to_string(), x["exchDisp"].as_str().unwrap_or("").to_string())))
        .collect()
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Ligne {
    pub nom: String,
    pub quantite: f64,
    /// ce que la ligne a coûté en tout, en euros
    pub cout: f64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Portefeuille {
    pub pseudo: String,
    pub especes: f64,
    pub lignes: Vec<(String, Ligne)>,
    pub journal: Vec<(String, String)>,
    /// (jour « AAAA-MM-JJ », valeur totale)
    pub courbe: Vec<(String, f64)>,
    pub debut: String,
    pub amis: Vec<Ami>,
}

impl Default for Portefeuille {
    fn default() -> Self {
        Portefeuille { pseudo: String::new(), especes: DEPART, lignes: vec![], journal: vec![], courbe: vec![], debut: String::new(), amis: vec![] }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Ami {
    pub pseudo: String,
    pub valeur: f64,
    pub date: String,
    pub debut: String,
}

impl Portefeuille {
    /// Achète `qte` (prix en euros). Erreur si pas assez d'argent.
    pub fn acheter(&mut self, symbole: &str, nom: &str, qte: f64, prix_eur: f64, quand: &str) -> Result<(), String> {
        let total = qte * prix_eur;
        if qte <= 0.0 {
            return Err("quantité nulle".into());
        }
        if total > self.especes + 1e-6 {
            return Err(format!("pas assez d'argent : il te reste {:.2} €", self.especes));
        }
        self.especes -= total;
        match self.lignes.iter_mut().find(|l| l.0 == symbole) {
            Some((_, l)) => {
                l.quantite += qte;
                l.cout += total;
            }
            None => self.lignes.push((symbole.to_string(), Ligne { nom: nom.to_string(), quantite: qte, cout: total })),
        }
        self.journal.push((quand.to_string(), format!("Achat de {} {} à {:.2} € ({:.2} €)", fmt_qte(qte), nom, prix_eur, total)));
        Ok(())
    }

    pub fn vendre(&mut self, symbole: &str, qte: f64, prix_eur: f64, quand: &str) -> Result<f64, String> {
        let k = self.lignes.iter().position(|l| l.0 == symbole).ok_or("tu n'as pas cette action")?;
        let l = &mut self.lignes[k].1;
        if qte <= 0.0 || qte > l.quantite + 1e-9 {
            return Err(format!("tu n'en as que {}", fmt_qte(l.quantite)));
        }
        let part = qte / l.quantite;
        let cout = l.cout * part;
        let recu = qte * prix_eur;
        l.quantite -= qte;
        l.cout -= cout;
        let nom = l.nom.clone();
        if l.quantite < 1e-9 {
            self.lignes.remove(k);
        }
        self.especes += recu;
        let gain = recu - cout;
        self.journal.push((quand.to_string(), format!("Vente de {} {} à {:.2} € ({:.2} €, {} {:.2} €)", fmt_qte(qte), nom, prix_eur, recu, if gain >= 0.0 { "gain" } else { "perte" }, gain.abs())));
        Ok(gain)
    }

    pub fn valeur(&self, prix_eur: &dyn Fn(&str) -> Option<f64>) -> f64 {
        self.especes + self.lignes.iter().map(|(s, l)| prix_eur(s).map(|p| p * l.quantite).unwrap_or(l.cout)).sum::<f64>()
    }

    /// Code à partager : « BOURSE: » + JSON en Base64.
    pub fn code(&self, valeur: f64, date: &str) -> String {
        let a = Ami { pseudo: if self.pseudo.trim().is_empty() { "Moi".into() } else { self.pseudo.trim().to_string() }, valeur: (valeur * 100.0).round() / 100.0, date: date.into(), debut: self.debut.clone() };
        format!("BOURSE:{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(serde_json::to_vec(&a).unwrap_or_default()))
    }
}

pub fn lire_code(s: &str) -> Option<Ami> {
    let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(s.trim().strip_prefix("BOURSE:")?).ok()?;
    let a: Ami = serde_json::from_slice(&b).ok()?;
    (a.valeur.is_finite() && a.valeur >= 0.0 && a.valeur < 1e9 && a.pseudo.chars().count() <= 30).then_some(a)
}

pub fn fmt_qte(q: f64) -> String {
    if (q - q.round()).abs() < 1e-9 { format!("{}", q.round() as i64) } else { format!("{q:.4}").trim_end_matches('0').to_string() }
}

pub fn euros(v: f64) -> String {
    let neg = v < 0.0;
    let c = (v.abs() * 100.0).round() as i64;
    let mut s = (c / 100).to_string();
    let mut k = s.len() as i64 - 3;
    while k > 0 {
        s.insert(k as usize, ' ');
        k -= 3;
    }
    format!("{}{s},{:02} €", if neg { "-" } else { "" }, c % 100)
}

/// « 29/11/2026 »
fn aujourdhui() -> String {
    let j = jour_iso();
    format!("{}/{}/{}", &j[8..10], &j[5..7], &j[..4])
}

fn jour_iso() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let z = s / 86400 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let j = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{j:02}", yoe + era * 400 + if m <= 2 { 1 } else { 0 })
}

fn courbe(ui: &mut egui::Ui, v: &[f64], largeur: f32, hauteur: f32) {
    let (zone, _) = ui.allocate_exact_size(Vec2::new(largeur, hauteur), Sense::hover());
    if v.len() < 2 {
        return;
    }
    let p = ui.painter_at(zone);
    let (min, max) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    let ecart = (max - min).max(1e-9);
    let col = if v.last() >= v.first() { Color32::from_rgb(70, 200, 110) } else { Color32::from_rgb(230, 80, 80) };
    let pts: Vec<Pos2> = v.iter().enumerate().map(|(k, x)| Pos2::new(zone.left() + k as f32 / (v.len() - 1) as f32 * zone.width(), zone.bottom() - ((x - min) / ecart) as f32 * (zone.height() - 4.0) - 2.0)).collect();
    p.add(egui::Shape::line(pts, Stroke::new(2.0_f32, col)));
}

pub struct Bourse {
    p: Portefeuille,
    cours: Arc<Mutex<HashMap<String, Cours>>>,
    taux: Arc<Mutex<HashMap<String, (f64, Instant)>>>,
    a_charger: Arc<Mutex<Vec<String>>>,
    dernier: Option<Instant>,
    onglet: usize,
    choisi: Option<(String, String)>,
    qte: f64,
    recherche: String,
    trouves: Arc<Mutex<Vec<(String, String, String)>>>,
    message: String,
    code_ami: String,
}

impl Bourse {
    pub fn new() -> Self {
        let mut p: Portefeuille = charger("bourse");
        if p.debut.is_empty() {
            p.debut = jour_iso();
        }
        let b = Bourse { p, cours: Arc::default(), taux: Arc::default(), a_charger: Arc::default(), dernier: None, onglet: 0, choisi: None, qte: 1.0, recherche: String::new(), trouves: Arc::default(), message: String::new(), code_ami: String::new() };
        // un seul fil de fond télécharge les cours demandés, un par un
        let (c, t, q) = (b.cours.clone(), b.taux.clone(), b.a_charger.clone());
        std::thread::spawn(move || loop {
            let s = q.lock().unwrap().pop();
            match s {
                Some(s) => {
                    if let Ok(mut x) = telecharger_cours(&s) {
                        let taux = taux_euro(&x.devise, &t);
                        x.prix *= taux;
                        x.veille *= taux;
                        for h in &mut x.historique {
                            *h *= taux;
                        }
                        c.lock().unwrap().insert(s, x);
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
                None => std::thread::sleep(Duration::from_millis(400)),
            }
        });
        b
    }

    fn demander(&self, symboles: impl IntoIterator<Item = String>) {
        let mut q = self.a_charger.lock().unwrap();
        for s in symboles {
            if !q.contains(&s) {
                q.insert(0, s);
            }
        }
    }

    fn prix(&self, s: &str) -> Option<f64> {
        self.cours.lock().unwrap().get(s).map(|c| c.prix)
    }

    fn enregistrer(&mut self) {
        // un point de la courbe par jour
        let v = self.p.valeur(&|s| self.prix(s));
        let j = jour_iso();
        match self.p.courbe.last_mut() {
            Some(x) if x.0 == j => x.1 = v,
            _ => self.p.courbe.push((j, v)),
        }
        enregistrer("bourse", &self.p);
    }

    fn fiche(&mut self, ui: &mut egui::Ui) {
        let Some((s, nom)) = self.choisi.clone() else { return };
        let c = self.cours.lock().unwrap().get(&s).cloned();
        egui::Frame::group(ui.style()).show(ui, |ui| {
            let Some(c) = c else {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("Cours de {nom}…"));
                });
                return;
            };
            let var = c.variation();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(if c.nom.is_empty() { &nom } else { &c.nom }).size(18.0).strong());
                ui.weak(&s);
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(euros(c.prix)).size(22.0).strong());
                ui.label(RichText::new(format!("{var:+.2} % aujourd'hui")).color(if var >= 0.0 { Color32::from_rgb(70, 200, 110) } else { Color32::from_rgb(230, 80, 80) }));
            });
            if c.devise != "EUR" {
                ui.weak(format!("Cotée en {}, prix converti en euros.", c.devise));
            }
            ui.weak("Le dernier mois :");
            courbe(ui, &c.historique, ui.available_width().min(420.0), 70.0);
            let possede = self.p.lignes.iter().find(|l| l.0 == s).map(|l| l.1.quantite).unwrap_or(0.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Quantité");
                let pas = if c.fractionnable { 0.01 } else { 1.0 };
                if !c.fractionnable {
                    self.qte = self.qte.round().max(1.0);
                }
                ui.add(egui::DragValue::new(&mut self.qte).range(pas..=1_000_000.0).speed(pas).max_decimals(if c.fractionnable { 4 } else { 0 }));
                ui.label(format!("= {}", euros(self.qte * c.prix)));
                let max = if c.fractionnable { (self.p.especes / c.prix * 10000.0).floor() / 10000.0 } else { (self.p.especes / c.prix).floor() };
                if max > 0.0 && ui.small_button(format!("max ({})", fmt_qte(max))).clicked() {
                    self.qte = max;
                }
                if ui.button(RichText::new("🟢 Acheter").strong()).clicked() {
                    self.message = match self.p.acheter(&s, if c.nom.is_empty() { &nom } else { &c.nom }, self.qte, c.prix, &aujourdhui()) {
                        Ok(()) => format!("✔ Acheté : {} {}", fmt_qte(self.qte), nom),
                        Err(e) => format!("✖ {e}"),
                    };
                    self.enregistrer();
                }
                if possede > 0.0 && ui.button(RichText::new("🔴 Vendre").strong()).clicked() {
                    let q = self.qte.min(possede);
                    self.message = match self.p.vendre(&s, q, c.prix, &aujourdhui()) {
                        Ok(g) => format!("✔ Vendu ({} {})", if g >= 0.0 { "gain" } else { "perte" }, euros(g.abs())),
                        Err(e) => format!("✖ {e}"),
                    };
                    self.enregistrer();
                }
            });
            if possede > 0.0 {
                ui.weak(format!("Tu en as {}.", fmt_qte(possede)));
            }
        });
    }
}

impl Outil for Bourse {
    fn nom(&self) -> &'static str {
        "📊 Bourse pour de faux"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        // les cours de ce qu'on possède et du marché, toutes les minutes
        if self.dernier.is_none_or(|d| d.elapsed() > Duration::from_secs(60)) {
            self.dernier = Some(Instant::now());
            let mut v: Vec<String> = POPULAIRES.iter().map(|x| x.0.to_string()).collect();
            v.extend(self.p.lignes.iter().map(|l| l.0.clone()));
            self.demander(v);
        }
        if !self.a_charger.lock().unwrap().is_empty() {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
        let valeur = self.p.valeur(&|s| self.prix(s));
        let gain = valeur - DEPART;
        ui.horizontal_wrapped(|ui| {
            ui.heading("📊 Bourse pour de faux");
            ui.label(RichText::new(euros(valeur)).size(22.0).strong());
            ui.label(RichText::new(format!("{} ({:+.2} %)", if gain >= 0.0 { format!("+{}", euros(gain)) } else { euros(gain) }, gain / DEPART * 100.0)).size(16.0).color(if gain >= 0.0 { Color32::from_rgb(70, 200, 110) } else { Color32::from_rgb(230, 80, 80) }));
            ui.label(format!("· 💶 à placer : {}", euros(self.p.especes)));
        });
        ui.weak("Argent pour de faux, vrais prix (avec un peu de retard). Une action, c'est un petit morceau d'une entreprise : si elle marche bien, sa valeur monte.");
        ui.horizontal_wrapped(|ui| {
            for (k, t) in ["📈 Marché", "💼 Mes actions", "🏆 Classement", "📜 Historique"].iter().enumerate() {
                ui.selectable_value(&mut self.onglet, k, *t);
            }
        });
        if !self.message.is_empty() {
            ui.label(RichText::new(&self.message).strong());
        }
        ui.separator();
        let cours = self.cours.lock().unwrap().clone();
        let mut choisir: Option<(String, String)> = None;
        match self.onglet {
            0 => {
                ui.horizontal_wrapped(|ui| {
                    let r = ui.add(egui::TextEdit::singleline(&mut self.recherche).hint_text("🔎 une entreprise (ex. : Peugeot, Spotify)").desired_width(260.0));
                    if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button("Chercher").clicked() {
                        let (q, t) = (self.recherche.clone(), self.trouves.clone());
                        std::thread::spawn(move || *t.lock().unwrap() = rechercher(&q));
                    }
                });
                for (s, n, place) in self.trouves.lock().unwrap().clone() {
                    if ui.selectable_label(false, format!("{n} · {s} · {place}")).clicked() {
                        choisir = Some((s.clone(), n.clone()));
                    }
                }
                self.fiche(ui);
                egui::ScrollArea::vertical().id_salt("marche").show(ui, |ui| {
                    let mut rubrique = "";
                    for (s, n, r) in POPULAIRES {
                        if r != rubrique {
                            rubrique = r;
                            ui.label(RichText::new(r).strong());
                        }
                        ui.horizontal_wrapped(|ui| {
                            let sel = self.choisi.as_ref().is_some_and(|c| c.0 == s);
                            if ui.selectable_label(sel, format!("{n}")).clicked() {
                                choisir = Some((s.to_string(), n.to_string()));
                            }
                            if let Some(c) = cours.get(s) {
                                ui.label(euros(c.prix));
                                let v = c.variation();
                                ui.colored_label(if v >= 0.0 { Color32::from_rgb(70, 200, 110) } else { Color32::from_rgb(230, 80, 80) }, format!("{v:+.2} %"));
                                courbe(ui, &c.historique, 80.0, 18.0);
                            } else {
                                ui.weak("…");
                            }
                        });
                    }
                });
            }
            1 => {
                if self.p.lignes.is_empty() {
                    ui.label("Tu n'as encore rien acheté : va dans « 📈 Marché » et choisis une entreprise.");
                }
                for (s, l) in self.p.lignes.clone() {
                    let prix = cours.get(&s).map(|c| c.prix);
                    let v = prix.map(|p| p * l.quantite).unwrap_or(l.cout);
                    let g = v - l.cout;
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(false, RichText::new(format!("{} × {}", fmt_qte(l.quantite), l.nom)).strong()).clicked() {
                            choisir = Some((s.clone(), l.nom.clone()));
                            self.onglet = 0;
                        }
                        ui.label(format!("vaut {}", euros(v)));
                        ui.colored_label(if g >= 0.0 { Color32::from_rgb(70, 200, 110) } else { Color32::from_rgb(230, 80, 80) }, format!("{}{} ({:+.1} %)", if g >= 0.0 { "+" } else { "" }, euros(g), if l.cout > 0.0 { g / l.cout * 100.0 } else { 0.0 }));
                    });
                }
                if self.p.courbe.len() >= 2 {
                    ui.label(RichText::new("Ma valeur jour après jour").strong());
                    let v: Vec<f64> = self.p.courbe.iter().map(|x| x.1).collect();
                    courbe(ui, &v, ui.available_width().min(500.0), 90.0);
                }
                ui.add_space(8.0);
                if ui.button("🔁 Recommencer avec 10 000 €").clicked() {
                    let amis = std::mem::take(&mut self.p.amis);
                    let pseudo = self.p.pseudo.clone();
                    self.p = Portefeuille { pseudo, amis, debut: jour_iso(), ..Default::default() };
                    self.enregistrer();
                    self.message = "Nouveau départ avec 10 000 € !".into();
                }
            }
            2 => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Mon pseudo :");
                    if ui.add(egui::TextEdit::singleline(&mut self.p.pseudo).desired_width(140.0)).changed() {
                        enregistrer("bourse", &self.p);
                    }
                    if ui.button("📋 Copier mon code").on_hover_text("À envoyer à tes amis pour le classement").clicked() {
                        ui.ctx().copy_text(self.p.code(valeur, &jour_iso()));
                        self.message = "Code copié : envoie-le à tes amis !".into();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.code_ami).hint_text("colle le code BOURSE:… d'un ami").desired_width(280.0));
                    if !self.code_ami.trim().is_empty() {
                        match lire_code(&self.code_ami) {
                            Some(a) => {
                                if ui.button(format!("➕ Ajouter {}", a.pseudo)).clicked() {
                                    self.p.amis.retain(|x| x.pseudo != a.pseudo);
                                    self.p.amis.push(a);
                                    self.code_ami.clear();
                                    enregistrer("bourse", &self.p);
                                }
                            }
                            None => {
                                ui.colored_label(Color32::LIGHT_RED, "code invalide");
                            }
                        }
                    }
                });
                let mut tableau: Vec<(String, f64, String, bool)> = self.p.amis.iter().map(|a| (a.pseudo.clone(), a.valeur, a.date.clone(), false)).collect();
                tableau.push((if self.p.pseudo.is_empty() { "Moi".into() } else { self.p.pseudo.clone() }, valeur, jour_iso(), true));
                tableau.sort_by(|a, b| b.1.total_cmp(&a.1));
                egui::Grid::new("classement_bourse").striped(true).show(ui, |ui| {
                    for (k, (n, v, d, moi)) in tableau.iter().enumerate() {
                        let medaille = ["🥇", "🥈", "🥉"].get(k).copied().unwrap_or("");
                        ui.label(format!("{medaille} {}", k + 1));
                        ui.label(if *moi { RichText::new(n).strong() } else { RichText::new(n) });
                        ui.label(euros(*v));
                        let g = (v / DEPART - 1.0) * 100.0;
                        ui.colored_label(if g >= 0.0 { Color32::from_rgb(70, 200, 110) } else { Color32::from_rgb(230, 80, 80) }, format!("{g:+.2} %"));
                        ui.weak(format!("au {d}"));
                        ui.end_row();
                    }
                });
                ui.weak("Chacun part de 10 000 €. Échangez vos codes de temps en temps pour mettre le classement à jour.");
            }
            _ => {
                if self.p.journal.is_empty() {
                    ui.weak("Rien pour l'instant.");
                }
                egui::ScrollArea::vertical().id_salt("journal_bourse").show(ui, |ui| {
                    for (d, t) in self.p.journal.iter().rev() {
                        ui.horizontal_wrapped(|ui| {
                            ui.weak(d);
                            ui.label(t);
                        });
                    }
                });
            }
        }
        if let Some(c) = choisir {
            self.demander([c.0.clone()]);
            self.choisi = Some(c);
            self.qte = 1.0;
            self.message.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portefeuille() {
        let mut p = Portefeuille::default();
        assert!(p.acheter("MC.PA", "LVMH", 10.0, 400.0, "j").is_ok());
        assert_eq!(p.especes, 6000.0);
        assert!(p.acheter("MC.PA", "LVMH", 100.0, 400.0, "j").is_err()); // pas assez
        assert!(p.acheter("MC.PA", "LVMH", 5.0, 200.0, "j").is_ok());
        let l = &p.lignes[0].1;
        assert_eq!((l.quantite, l.cout), (15.0, 5000.0));
        // la moitié vendue à 500 € : coût moyen 333,33 €
        let g = p.vendre("MC.PA", 7.5, 500.0, "j").unwrap();
        assert!((g - 1250.0).abs() < 1e-6, "{g}");
        assert!(p.vendre("MC.PA", 100.0, 500.0, "j").is_err());
        p.vendre("MC.PA", 7.5, 500.0, "j").unwrap();
        assert!(p.lignes.is_empty());
        assert!((p.valeur(&|_| None) - 12500.0).abs() < 1e-6);
        let a = lire_code(&p.code(12500.0, "2026-11-29")).unwrap();
        assert_eq!((a.pseudo.as_str(), a.valeur), ("Moi", 12500.0));
        assert!(lire_code("BOURSE:@@").is_none());
        assert_eq!(euros(-1234.5), "-1 234,50 €");
        assert_eq!(fmt_qte(2.0), "2");
        assert_eq!(fmt_qte(0.125), "0.125");
    }

    #[test]
    fn yahoo() {
        let j = serde_json::json!({"chart": {"result": [{"meta": {"currency": "EUR", "longName": "LVMH", "regularMarketPrice": 400.95, "chartPreviousClose": 388.25, "instrumentType": "EQUITY"}, "indicators": {"quote": [{"close": [388.25, null, 385.0]}]}}]}});
        let c = lire_cours(&j).unwrap();
        assert_eq!((c.prix, c.historique.len(), c.fractionnable), (400.95, 2, false));
        assert!((c.variation() - 3.27).abs() < 0.01);
        if let Ok(d) = std::env::var("DONNEES_CIEL") {
            let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{d}/yahoo.json")).unwrap()).unwrap();
            let c = lire_cours(&j).unwrap();
            println!("{c:?}");
            assert!(c.prix > 0.0 && c.historique.len() > 10);
        }
    }
}
