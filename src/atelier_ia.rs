//! Atelier d'écriture avec l'IA locale (llama.cpp, rien ne part sur internet) : résumer en 5 lignes (827),
//! reformuler plus gentiment (828), corriger un e-mail (829), expliquer un mot ou une phrase (830),
//! idées de cadeaux (831), préparer un exposé (833), lettre de motivation à partir du CV (839).
use crate::ia::{dossier, fichier, Llama, MODELES};
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, RichText};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const ONGLETS: [&str; 7] = ["📝 Résumer", "🌸 Plus gentil", "✉ Corriger un e-mail", "💡 Expliquer", "🎁 Idées de cadeaux", "🎤 Préparer un exposé", "💼 Lettre de motivation"];

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Champs {
    modele: usize,
    texte: [String; 4],
    age: String,
    lien: String,
    passions: String,
    budget: u32,
    sujet: String,
    niveau: usize,
    minutes: u32,
    cv: String,
    poste: String,
    entreprise: String,
}

impl Default for Champs {
    fn default() -> Self {
        Champs {
            modele: 1,
            texte: Default::default(),
            age: String::new(),
            lien: String::new(),
            passions: String::new(),
            budget: 30,
            sujet: String::new(),
            niveau: 1,
            minutes: 5,
            cv: String::new(),
            poste: String::new(),
            entreprise: String::new(),
        }
    }
}

const NIVEAUX: [&str; 4] = ["primaire", "collège", "lycée", "adulte"];

/// Consigne (système) et demande (utilisateur) pour l'onglet `o`, ou None s'il manque quelque chose.
pub fn consigne(o: usize, c: &Champs) -> Option<(String, String)> {
    let t = |i: usize| c.texte[i].trim().to_string();
    let r = match o {
        0 if !t(0).is_empty() => ("Tu résumes des textes en français. Réponds uniquement par un résumé de 5 lignes au maximum, en phrases simples, sans introduction ni conclusion.".into(), format!("Résume ce texte en 5 lignes :\n\n{}", t(0))),
        1 if !t(1).is_empty() => ("Tu aides à écrire des messages plus gentils et plus calmes, en français, sans changer ce que la personne veut dire. Garde le tutoiement ou le vouvoiement d'origine. Donne seulement le message réécrit.".into(), format!("Réécris ce message pour qu'il soit plus gentil et plus poli, sans perdre le fond :\n\n{}", t(1))),
        2 if !t(2).is_empty() => ("Tu es correcteur. Corrige l'orthographe, la grammaire, la ponctuation et les tournures maladroites d'un e-mail en français, sans changer son ton. Donne d'abord l'e-mail corrigé complet, puis une ligne « Corrections : » avec la liste courte des fautes corrigées.".into(), format!("Corrige cet e-mail :\n\n{}", t(2))),
        3 if !t(3).is_empty() => ("Tu expliques des mots, des expressions et des phrases compliquées à un enfant de 12 ans, en français. Réponds en 3 à 6 phrases simples, avec un exemple de la vie de tous les jours.".into(), format!("Explique simplement : « {} »", t(3))),
        4 if !c.passions.trim().is_empty() => ("Tu proposes des idées de cadeaux originales et concrètes, en français. Donne une liste numérotée de 10 idées, chacune avec un prix approximatif en euros et une demi-phrase qui dit pourquoi elle plaira. Respecte le budget.".into(), format!("Cadeau pour : {} ({}). Ce qu'il ou elle aime : {}. Budget : {} euros au maximum.", if c.lien.trim().is_empty() { "une personne" } else { c.lien.trim() }, if c.age.trim().is_empty() { "âge inconnu".to_string() } else { format!("{} ans", c.age.trim()) }, c.passions.trim(), c.budget)),
        5 if !c.sujet.trim().is_empty() => ("Tu aides à préparer des exposés oraux en français. Donne : un titre accrocheur, une phrase d'introduction qui capte l'attention, un plan en 3 parties avec 3 idées clés chacune, une conclusion avec une question pour la classe, et 3 conseils pour bien parler devant les autres. Adapte le vocabulaire au niveau demandé.".into(), format!("Sujet de l'exposé : {}. Niveau : {}. Durée : {} minutes.", c.sujet.trim(), NIVEAUX[c.niveau.min(3)], c.minutes)),
        6 if !c.cv.trim().is_empty() && !c.poste.trim().is_empty() => ("Tu écris des lettres de motivation en français, sobres et sincères, d'une page au maximum : objet, formule d'appel, trois paragraphes (pourquoi cette entreprise, ce que j'apporte en m'appuyant sur le CV, ma motivation et ma disponibilité), formule de politesse. N'invente aucune expérience ni diplôme qui ne sont pas dans le CV. Laisse [entre crochets] ce qu'il faut compléter.".into(), format!("Poste visé : {}\nEntreprise : {}\n\nMon CV :\n{}", c.poste.trim(), if c.entreprise.trim().is_empty() { "[nom de l'entreprise]" } else { c.entreprise.trim() }, c.cv.trim())),
        _ => return None,
    };
    Some(r)
}

pub struct AtelierIa {
    c: Champs,
    onglet: usize,
    reponse: Arc<Mutex<String>>,
    etat: Arc<Mutex<String>>,
    llama: Arc<Mutex<Option<Llama>>>,
    occupe: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

impl AtelierIa {
    pub fn new() -> Self {
        let mut c: Champs = charger("atelier_ia");
        c.modele = c.modele.min(MODELES.len() - 1);
        AtelierIa { c, onglet: 0, reponse: Arc::default(), etat: Arc::default(), llama: Arc::default(), occupe: Arc::default(), stop: Arc::default() }
    }

    fn lancer(&mut self) {
        let Some((systeme, demande)) = consigne(self.onglet, &self.c) else { return };
        if self.occupe.swap(true, Relaxed) {
            return;
        }
        self.reponse.lock().unwrap().clear();
        self.stop.store(false, Relaxed);
        let (rep, ll, et, oc, st) = (self.reponse.clone(), self.llama.clone(), self.etat.clone(), self.occupe.clone(), self.stop.clone());
        let choix = MODELES[self.c.modele];
        std::thread::spawn(move || {
            let r = (|| -> Result<(), String> {
                let modele = fichier(choix.2, choix.1, &et, &format!("l'IA « {} » ({}, une seule fois)", choix.0, choix.3))?;
                {
                    let mut l = ll.lock().unwrap();
                    if l.as_ref().is_none_or(|x| x.modele() != modele) {
                        *l = None;
                        *l = Some(Llama::demarrer(&modele, None, 8767, &et)?);
                    }
                }
                *et.lock().unwrap() = "L'IA écrit…".into();
                let g = ll.lock().unwrap();
                let l = g.as_ref().ok_or("IA arrêtée")?;
                let conv = serde_json::json!([{"role": "system", "content": systeme}, {"role": "user", "content": demande}]);
                l.discuter(conv, 1200, &st, |m| rep.lock().unwrap().push_str(m))?;
                *et.lock().unwrap() = String::new();
                Ok(())
            })();
            if let Err(e) = r {
                *et.lock().unwrap() = format!("✖ {e}");
            }
            oc.store(false, Relaxed);
        });
    }
}

impl Outil for AtelierIa {
    fn nom(&self) -> &'static str {
        "✨ Atelier d'écriture IA"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Atelier d'écriture IA");
        ui.weak("Une IA qui tourne sur ton ordinateur : tes textes ne partent pas sur internet. Elle peut se tromper, relis toujours avant d'envoyer.");
        let avant = self.c.clone();
        let occupe = self.occupe.load(Relaxed);
        ui.horizontal_wrapped(|ui| {
            for (k, n) in ONGLETS.iter().enumerate() {
                ui.selectable_value(&mut self.onglet, k, *n);
            }
        });
        ui.horizontal(|ui| {
            ui.label("IA :");
            ui.add_enabled_ui(!occupe, |ui| {
                egui::ComboBox::from_id_salt("modele_atelier").selected_text(MODELES[self.c.modele].0).show_ui(ui, |ui| {
                    for (k, m) in MODELES.iter().enumerate() {
                        let deja = dossier().join(m.1).is_file();
                        ui.selectable_value(&mut self.c.modele, k, format!("{} — {}{}", m.0, m.3, if deja { " ✔" } else { "" }));
                    }
                });
            });
        });
        ui.separator();
        let c = &mut self.c;
        let zone = |ui: &mut egui::Ui, t: &mut String, indice: &str, lignes: usize| {
            ui.add(egui::TextEdit::multiline(t).desired_rows(lignes).desired_width(f32::INFINITY).hint_text(indice));
        };
        match self.onglet {
            0 => zone(ui, &mut c.texte[0], "Colle ici un long texte (article, cours, message…)", 8),
            1 => zone(ui, &mut c.texte[1], "Colle le message que tu veux adoucir…", 6),
            2 => zone(ui, &mut c.texte[2], "Colle ton e-mail avant de l'envoyer…", 8),
            3 => zone(ui, &mut c.texte[3], "Un mot, une expression ou une phrase que tu ne comprends pas…", 2),
            4 => {
                egui::Grid::new("cadeau").num_columns(2).show(ui, |ui| {
                    ui.label("Pour qui ?");
                    ui.add(egui::TextEdit::singleline(&mut c.lien).hint_text("ma sœur, mon grand-père, un collègue…"));
                    ui.end_row();
                    ui.label("Âge");
                    ui.add(egui::TextEdit::singleline(&mut c.age).desired_width(60.0));
                    ui.end_row();
                    ui.label("Ce qu'il ou elle aime");
                    ui.add(egui::TextEdit::multiline(&mut c.passions).desired_rows(2).hint_text("le foot, les mangas, cuisiner, les plantes…"));
                    ui.end_row();
                    ui.label("Budget");
                    crate::outil::curseur(ui, egui::Slider::new(&mut c.budget, 5..=500).logarithmic(true).suffix(" €"));
                    ui.end_row();
                });
            }
            5 => {
                egui::Grid::new("expose").num_columns(2).show(ui, |ui| {
                    ui.label("Sujet");
                    ui.add(egui::TextEdit::singleline(&mut c.sujet).hint_text("les volcans, Marie Curie, le recyclage…"));
                    ui.end_row();
                    ui.label("Niveau");
                    ui.horizontal(|ui| {
                        for (k, n) in NIVEAUX.iter().enumerate() {
                            ui.selectable_value(&mut c.niveau, k, *n);
                        }
                    });
                    ui.end_row();
                    ui.label("Durée");
                    crate::outil::curseur(ui, egui::Slider::new(&mut c.minutes, 2..=30).suffix(" min"));
                    ui.end_row();
                });
            }
            _ => {
                egui::Grid::new("lettre").num_columns(2).show(ui, |ui| {
                    ui.label("Poste visé");
                    ui.add(egui::TextEdit::singleline(&mut c.poste).hint_text("vendeur, stage en boulangerie, alternance…"));
                    ui.end_row();
                    ui.label("Entreprise");
                    ui.text_edit_singleline(&mut c.entreprise);
                    ui.end_row();
                });
                ui.horizontal(|ui| {
                    ui.label("Ton CV (colle le texte) :");
                    #[cfg(not(target_os = "android"))]
                    if ui.small_button("📂 depuis un fichier texte").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Texte", &["txt", "md"]).pick_file() {
                            c.cv = std::fs::read_to_string(p).unwrap_or_default();
                        }
                    }
                });
                zone(ui, &mut c.cv, "Formation, expériences, qualités, loisirs…", 6);
            }
        }
        let pret = consigne(self.onglet, &self.c).is_some();
        ui.horizontal(|ui| {
            if occupe {
                if ui.button("⏹ Stop").clicked() {
                    self.stop.store(true, Relaxed);
                }
                ui.spinner();
            } else if ui.add_enabled(pret, egui::Button::new(RichText::new("✨ Demander à l'IA").strong())).clicked() {
                self.lancer();
            }
            let e = self.etat.lock().unwrap().clone();
            ui.label(e);
        });
        let rep = self.reponse.lock().unwrap().clone();
        if !rep.is_empty() {
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Frame::new().fill(egui::Color32::from_rgb(40, 44, 54)).corner_radius(10.0).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(&rep);
                });
                if !occupe && ui.button("📋 Copier").clicked() {
                    ui.ctx().copy_text(rep.clone());
                }
            });
        }
        if occupe {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        if self.c != avant {
            enregistrer("atelier_ia", &self.c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consignes() {
        let mut c = Champs::default();
        for o in 0..7 {
            assert!(consigne(o, &c).is_none());
        }
        c.texte[0] = "Un texte.".into();
        assert!(consigne(0, &c).unwrap().1.contains("Un texte."));
        c.passions = "le dessin".into();
        assert!(consigne(4, &c).unwrap().1.contains("30 euros"));
        c.cv = "Bac pro".into();
        assert!(consigne(6, &c).is_none());
        c.poste = "vendeur".into();
        assert!(consigne(6, &c).unwrap().1.contains("[nom de l'entreprise]"));
    }
}
