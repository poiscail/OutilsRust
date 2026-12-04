//! 📡 Radar Bluetooth sur téléphone : demande l'autorisation, puis l'outil commun écoute via Android.
use crate::outil::{Cat, Outil};
use eframe::egui::{self, RichText};

pub struct RadarTel(crate::radar_bt::RadarBt);

impl RadarTel {
    pub fn new() -> Self {
        RadarTel(crate::radar_bt::RadarBt::avec_sonde(crate::android::bluetooth_proches))
    }
}

impl Outil for RadarTel {
    fn nom(&self) -> &'static str {
        self.0.nom()
    }
    fn cat(&self) -> Cat {
        self.0.cat()
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let p = crate::android::permission_bluetooth();
        if !crate::android::a_permission(p) {
            ui.heading("Radar Bluetooth");
            ui.label("Pour voir les appareils Bluetooth autour de toi, Outils a besoin de l'autorisation « Appareils à proximité ».");
            if crate::android::refusee(p) {
                ui.label("Tu l'as refusée : donne-la dans les réglages d'Android (Applis › Outils › Autorisations).");
                if ui.button("⚙ Ouvrir les réglages").clicked() {
                    crate::android::ouvrir_reglage("android.settings.APPLICATION_DETAILS_SETTINGS", true);
                }
            } else if ui.button(RichText::new("📡 Autoriser").size(18.0)).clicked() {
                crate::android::demander(&[p]);
            }
            return;
        }
        if crate::android::version_android() < 31 {
            crate::commun::localisation_ui(ui); // jusqu'à Android 11, pas de Bluetooth autour sans localisation
        }
        self.0.ui(ui);
    }
}
