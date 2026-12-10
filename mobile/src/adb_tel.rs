//! Moteur des « super-pouvoirs » : Outils se connecte au débogage sans fil de son propre téléphone,
//! comme un ordinateur avec `adb`, et lance des commandes « shell » (vider les caches, retirer une
//! appli préinstallée…). Bibliothèque libadb (MIT) ; la partie Android est dans SuperPouvoirs.java.
use crate::android;
use libadb::keys::rsa::rand_core::OsRng;
use libadb::keys::{AdbKey, KeyName};
use libadb::shell::v2;
use libadb::tls::{TlsClientConfig, TlsIdentity};
use libadb::transport::tls::MaybeTls;
use libadb::{Connection, ConnectionConfig, Feature, HostBanner, TokioTcp};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn fichier(nom: &str) -> PathBuf {
    crate::outil::chemin("x").with_file_name(nom)
}

fn java(methode: &str) -> String {
    android::java_texte("SuperPouvoirs", methode)
}

/// Clé RSA d'Outils (créée une fois, gardée dans le dossier privé).
fn cle() -> Result<AdbKey, String> {
    let nom = KeyName::new("outils@telephone").map_err(|e| e.to_string())?;
    if let Ok(pem) = std::fs::read_to_string(fichier("adb_cle.pem")) {
        return AdbKey::from_pkcs8_pem(&pem, &mut OsRng, nom).map_err(|e| e.to_string());
    }
    let k = AdbKey::generate(&mut OsRng, nom).map_err(|e| e.to_string())?;
    let pem = k.to_pkcs8_pem().map_err(|e| e.to_string())?;
    std::fs::write(fichier("adb_cle.pem"), pem.as_bytes()).map_err(|e| e.to_string())?;
    Ok(k)
}

fn tls(k: &AdbKey) -> Result<TlsClientConfig, String> {
    let id = TlsIdentity::from_key(k, &mut OsRng).map_err(|e| e.to_string())?;
    TlsClientConfig::adb(&id).map_err(|e| e.to_string())
}

fn bloquer<T>(f: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    tokio::runtime::Builder::new_current_thread().enable_io().build().map_err(|e| e.to_string())?.block_on(f)
}

/// Ports trouvés par mDNS : (association, connexion), 0 si pas encore vu.
fn ports() -> (u16, u16) {
    let t = java("chercher");
    let p = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)).and_then(|v| v.parse().ok()).unwrap_or(0);
    (p("pair="), p("connect="))
}

/// Outils est-il déjà associé ?
pub fn associe() -> bool {
    fichier("adb_associe").exists()
}

/// Démarre la recherche des ports (à appeler tôt : mDNS met quelques secondes).
pub fn preparer() {
    let _ = ports();
}

/// Association : affiche la notification, attend le code tapé dedans, puis s'associe.
/// Ensuite Outils se donne le droit d'allumer et de couper le débogage sans fil tout seul.
pub fn associer() -> Result<String, String> {
    // pendant qu'on tape le code dans les Réglages, Outils est en arrière-plan : Android pourrait le
    // mettre en pause. Le service « au premier plan » le garde actif le temps de l'association.
    android::veille(true);
    let r = associer_actif();
    let veille = crate::outil::charger::<serde_json::Value>("telephone")["veille"].as_bool().unwrap_or(false);
    if !veille {
        android::veille(false);
    }
    r
}

fn associer_actif() -> Result<String, String> {
    let _ = std::fs::remove_file(fichier("adb_code.txt"));
    let _ = ports();
    java("demanderCode");
    let debut = Instant::now();
    let code = loop {
        if debut.elapsed() > Duration::from_secs(300) {
            return Err("Pas de code reçu en 5 minutes.".into());
        }
        if let Ok(c) = std::fs::read_to_string(fichier("adb_code.txt")) {
            break c.trim().to_string();
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    let port = (0..40).find_map(|_| {
        let p = ports().0;
        if p == 0 {
            std::thread::sleep(Duration::from_millis(500));
        }
        (p != 0).then_some(p)
    });
    let Some(port) = port else {
        android::notifier(4700, "Outils : association ratée", "Écran d'association introuvable : laisse-le ouvert et recommence.");
        return Err("Écran d'association introuvable (le téléphone doit être en Wi-Fi).".into());
    };
    let k = cle()?;
    let r = bloquer(async {
        let t = tls(&k)?;
        let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.map_err(|e| e.to_string())?;
        let mut m = MaybeTls::plain(TokioTcp::new(tcp));
        libadb::pairing::pair(&mut m, &t, &k, &code, &mut OsRng).await.map_err(|e| format!("{e}"))?;
        Ok(())
    });
    if let Err(e) = r {
        android::notifier(4700, "Outils : association ratée", "Code faux ou expiré : recommence.");
        return Err(format!("Association ratée : {e}"));
    }
    let _ = std::fs::write(fichier("adb_associe"), "oui");
    android::notifier(4700, "Outils : super-pouvoirs prêts ✔", "Tu peux revenir dans Outils.");
    // le droit d'allumer et couper le débogage tout seul (pas grave si refusé)
    let _ = executer(&["pm grant fr.poiscail.outils android.permission.WRITE_SECURE_SETTINGS"]);
    Ok("✔ Associé : les super-pouvoirs sont prêts.".into())
}

/// Lance des commandes shell et renvoie leurs sorties. Allume le débogage sans fil si besoin
/// (et le recoupe après) quand Outils en a le droit.
pub fn executer(cmds: &[&str]) -> Result<Vec<String>, String> {
    let deja = java("allume") == "oui";
    let peut = java("peutAllumer") == "oui";
    if !deja {
        if !peut {
            return Err("Allume le « Débogage sans fil » dans les options pour les développeurs, puis recommence.".into());
        }
        java("oublier");
        java("allumer");
    }
    let resultat = (|| {
        let debut = Instant::now();
        let port = loop {
            let p = ports().1;
            if p != 0 {
                break p;
            }
            if debut.elapsed() > Duration::from_secs(20) {
                return Err("Débogage sans fil introuvable : il faut être connecté en Wi-Fi.".to_string());
            }
            std::thread::sleep(Duration::from_millis(400));
        };
        let k = cle()?;
        bloquer(async {
            let t = tls(&k)?;
            let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.map_err(|e| e.to_string())?;
            let _ = tcp.set_nodelay(true);
            let mut c = Connection::connect_tls(MaybeTls::plain(TokioTcp::new(tcp)), k, HostBanner::Features(&[Feature::ShellV2]), ConnectionConfig::new(), &t).await.map_err(|e| format!("Connexion refusée ({e}) : refais l'association."))?;
            let mut rx = vec![0u8; 64 * 1024];
            let mut v = vec![];
            for cmd in cmds {
                let o = v2::exec(&mut c, cmd, &mut rx).await.map_err(|e| e.to_string())?;
                v.push(format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)));
            }
            Ok(v)
        })
    })();
    if !deja {
        java("eteindre");
    }
    resultat
}

/// Échappe un nom pour le shell (paquets, permissions : lettres, chiffres, points, _).
pub fn sur(x: &str) -> bool {
    !x.is_empty() && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

#[cfg(test)]
mod tests {
    #[test]
    fn noms_surs() {
        assert!(super::sur("com.whatsapp"));
        assert!(super::sur("android.permission.CAMERA"));
        assert!(!super::sur("com.x; rm -rf /"));
        assert!(!super::sur(""));
    }
}
