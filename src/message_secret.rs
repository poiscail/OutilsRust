//! Chiffrer un texte pour l'envoyer à un ami (703) : mot de passe partagé, Argon2id + AES-256-GCM,
//! résultat en texte à copier dans n'importe quelle messagerie. PC, Linux et téléphone.
use crate::outil::{Cat, Outil};
use aes_gcm::aead::{Aead, KeyInit};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use eframe::egui::{self, RichText};

const ENTETE: &str = "OUTILS-SECRET:";

fn cle(mdp: &str, sel: &[u8]) -> Result<[u8; 32], String> {
    let mut k = [0u8; 32];
    argon2::Argon2::default().hash_password_into(mdp.as_bytes(), sel, &mut k).map_err(|e| e.to_string())?;
    Ok(k)
}

pub fn chiffrer(texte: &str, mdp: &str) -> Result<String, String> {
    let mut sel = [0u8; 16];
    let mut nonce = [0u8; 12];
    getrandom::getrandom(&mut sel).map_err(|e| e.to_string())?;
    getrandom::getrandom(&mut nonce).map_err(|e| e.to_string())?;
    let k = cle(mdp, &sel)?;
    let c = aes_gcm::Aes256Gcm::new_from_slice(&k).map_err(|e| e.to_string())?;
    let chiffre = c.encrypt(aes_gcm::Nonce::from_slice(&nonce), texte.as_bytes()).map_err(|_| "chiffrement impossible".to_string())?;
    let mut tout = sel.to_vec();
    tout.extend_from_slice(&nonce);
    tout.extend(chiffre);
    Ok(format!("{ENTETE}{}", B64.encode(tout)))
}

pub fn dechiffrer(message: &str, mdp: &str) -> Result<String, String> {
    let m: String = message.split_whitespace().collect();
    let b = m.strip_prefix(ENTETE).unwrap_or(&m);
    let tout = B64.decode(b).map_err(|_| "Ce n'est pas un message chiffré par Outils (ou il a été coupé).".to_string())?;
    if tout.len() < 28 + 16 {
        return Err("Message trop court : il a sans doute été coupé.".into());
    }
    let k = cle(mdp, &tout[..16])?;
    let c = aes_gcm::Aes256Gcm::new_from_slice(&k).map_err(|e| e.to_string())?;
    let clair = c.decrypt(aes_gcm::Nonce::from_slice(&tout[16..28]), &tout[28..]).map_err(|_| "Mauvais mot de passe, ou message modifié.".to_string())?;
    String::from_utf8(clair).map_err(|_| "Message illisible.".to_string())
}

pub struct ChiffrerTexte {
    mode: usize,
    texte: String,
    mdp: String,
    resultat: Result<String, String>,
    voir: bool,
}

impl ChiffrerTexte {
    pub fn new() -> Self {
        ChiffrerTexte { mode: 0, texte: String::new(), mdp: String::new(), resultat: Ok(String::new()), voir: false }
    }
}

impl Outil for ChiffrerTexte {
    fn nom(&self) -> &'static str {
        "✉ Message chiffré pour un ami"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Message chiffré pour un ami");
        ui.weak("Ton texte devient une suite de lettres illisible. Envoie-la par n'importe quelle messagerie : seul quelqu'un qui connaît le mot de passe peut la relire (avec Outils). Donne le mot de passe autrement (de vive voix, par exemple).");
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_value(&mut self.mode, 0, "🔒 Chiffrer").clicked() || ui.selectable_value(&mut self.mode, 1, "🔓 Déchiffrer").clicked() {
                self.resultat = Ok(String::new());
            }
        });
        ui.label(if self.mode == 0 { "Ton message :" } else { "Le message reçu (commence par OUTILS-SECRET:) :" });
        ui.add(egui::TextEdit::multiline(&mut self.texte).desired_rows(5).desired_width(f32::INFINITY));
        ui.horizontal_wrapped(|ui| {
            ui.label("Mot de passe :");
            ui.add(egui::TextEdit::singleline(&mut self.mdp).password(!self.voir));
            ui.checkbox(&mut self.voir, "voir");
        });
        if self.mode == 0 && !self.mdp.is_empty() && self.mdp.chars().count() < 10 {
            ui.colored_label(egui::Color32::from_rgb(230, 160, 60), "Mot de passe court : plus il est long, plus c'est sûr (une petite phrase, c'est bien).");
        }
        let pret = !self.texte.trim().is_empty() && !self.mdp.is_empty();
        if ui.add_enabled(pret, egui::Button::new(RichText::new(if self.mode == 0 { "🔒 Chiffrer" } else { "🔓 Déchiffrer" }).strong())).clicked() {
            self.resultat = if self.mode == 0 { chiffrer(&self.texte, &self.mdp) } else { dechiffrer(&self.texte, &self.mdp) };
        }
        match &self.resultat {
            Ok(r) if !r.is_empty() => {
                ui.separator();
                let mut r2 = r.clone();
                ui.add(egui::TextEdit::multiline(&mut r2).desired_rows(4).desired_width(f32::INFINITY));
                if ui.button("📋 Copier").clicked() {
                    ui.ctx().copy_text(r.clone());
                }
            }
            Err(e) => {
                ui.colored_label(egui::Color32::from_rgb(230, 90, 90), format!("✖ {e}"));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour() {
        let c = chiffrer("Rendez-vous à 15 h 🙂", "chat bleu").unwrap();
        assert!(c.starts_with(ENTETE));
        assert_eq!(dechiffrer(&c, "chat bleu").unwrap(), "Rendez-vous à 15 h 🙂");
        assert!(dechiffrer(&c, "chat vert").is_err());
    }
}
