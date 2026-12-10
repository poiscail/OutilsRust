//! Partagé par le serveur « téléphone » du PC (Windows) et celui de la version Linux :
//! clé d'accès, code d'appairage à 6 chiffres, lecture des requêtes HTTP et noms des fichiers reçus.
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Clé d'accès du téléphone (14 lettres et chiffres sans ambiguïté : ni « l », ni « 1 », ni « 0 »).
pub fn nouvelle_cle() -> String {
    const A: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut b = [0u8; 14];
    let _ = getrandom::getrandom(&mut b);
    b.iter().map(|x| A[*x as usize % A.len()] as char).collect()
}

// ---------- code d'appairage ----------

/// Code à 6 chiffres affiché sur l'ordinateur et sa date de fin.
static CODE: Mutex<Option<(String, Instant)>> = Mutex::new(None);
/// Codes faux tapés depuis le dernier code affiché : au-delà de `ESSAIS_MAX`, le code est annulé
/// (sinon on pourrait essayer le million de codes en parallèle pendant ses 10 minutes).
static ESSAIS: AtomicU32 = AtomicU32::new(0);
pub const ESSAIS_MAX: u32 = 5;

pub fn nouveau_code() -> String {
    let mut b = [0u8; 4];
    let _ = getrandom::getrandom(&mut b);
    let c = format!("{:06}", u32::from_le_bytes(b) % 1_000_000);
    ESSAIS.store(0, Relaxed);
    *CODE.lock().unwrap() = Some((c.clone(), Instant::now() + Duration::from_secs(600)));
    c
}

/// Code encore valable et sa date de fin (pour l'afficher).
pub fn code_en_cours() -> Option<(String, Instant)> {
    CODE.lock().unwrap().clone().filter(|(_, fin)| Instant::now() < *fin)
}

/// Le bon code ne sert qu'une fois ; trop de codes faux l'annulent.
pub fn code_valide(c: &str) -> bool {
    let mut g = CODE.lock().unwrap();
    match &*g {
        Some((code, fin)) if Instant::now() < *fin => {
            if code == c.trim() {
                *g = None;
                return true;
            }
            if ESSAIS.fetch_add(1, Relaxed) + 1 >= ESSAIS_MAX {
                *g = None; // il faudra afficher un nouveau code
            }
            false
        }
        _ => false,
    }
}

// ---------- requêtes HTTP ----------

pub struct Requete {
    pub methode: String,
    pub chemin: String,
    pub params: Vec<(String, String)>,
    pub longueur: u64,
    /// clé gardée par le navigateur du téléphone (cookie « k= »)
    pub cookie_cle: Option<String>,
}

impl Requete {
    pub fn param(&self, k: &str) -> Option<&str> {
        self.params.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str())
    }
}

/// Lit la ligne de requête et les en-têtes (le corps reste dans le lecteur).
pub fn lire_requete(r: &mut impl BufRead) -> Option<Requete> {
    let decoder = crate::secu_mdp::decoder_url;
    let mut l = String::new();
    r.read_line(&mut l).ok()?;
    let mut p = l.split_whitespace();
    let methode = p.next()?.to_string();
    let cible = p.next()?.to_string();
    let (chemin, q) = cible.split_once('?').unwrap_or((&cible, ""));
    let params = q.split('&').filter(|x| !x.is_empty()).map(|x| {
        let (a, b) = x.split_once('=').unwrap_or((x, ""));
        (decoder(a), decoder(b))
    }).collect();
    let (mut longueur, mut cookie_cle) = (0, None);
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).ok()? == 0 || h.trim().is_empty() {
            break;
        }
        let Some((k, v)) = h.split_once(':') else { continue };
        match k.trim().to_ascii_lowercase().as_str() {
            "content-length" => longueur = v.trim().parse().unwrap_or(0),
            "cookie" => cookie_cle = v.split(';').find_map(|c| c.trim().strip_prefix("k=").map(str::to_string)),
            _ => {}
        }
    }
    Some(Requete { methode, chemin: decoder(chemin), params, longueur, cookie_cle })
}

// ---------- fichiers reçus ----------

/// Nom de fichier reçu sans dossier ni caractère interdit sous Windows.
pub fn nom_recu(n: &str) -> String {
    let base = n.rsplit(['/', '\\']).next().unwrap_or("");
    let s: String = base.chars().map(|c| if r#":*?"<>|"#.contains(c) || c.is_control() { '_' } else { c }).collect();
    let s = s.trim().trim_matches('.').to_string();
    if s.is_empty() { "fichier".into() } else { s }
}

/// `dossier/nom`, ou `dossier/nom (2).ext`… s'il existe déjà.
pub fn libre(dossier: &Path, nom: &str) -> PathBuf {
    let p = dossier.join(nom);
    if !p.exists() {
        return p;
    }
    let (base, ext) = nom.rsplit_once('.').map(|(b, e)| (b.to_string(), format!(".{e}"))).unwrap_or((nom.to_string(), String::new()));
    (2..).map(|i| dossier.join(format!("{base} ({i}){ext}"))).find(|p| !p.exists()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Read};

    #[test]
    fn appairage_resiste_aux_essais() {
        let c = nouveau_code();
        assert_eq!(code_en_cours().map(|x| x.0), Some(c.clone()));
        let faux = if c == "000000" { "111111" } else { "000000" };
        for _ in 0..ESSAIS_MAX - 1 {
            assert!(!code_valide(faux));
        }
        assert!(code_valide(&format!(" {c} ")), "le bon code marche encore après quelques erreurs");
        assert!(!code_valide(&c), "un code ne sert qu'une fois");
        let c = nouveau_code();
        for _ in 0..ESSAIS_MAX {
            assert!(!code_valide(faux));
        }
        assert!(!code_valide(&c), "trop d'essais : le code est annulé");
        assert!(code_en_cours().is_none());
    }

    #[test]
    fn requetes() {
        let brut = b"POST /envoyer?nom=photo%20%C3%A9t%C3%A9.jpg&k=abc HTTP/1.1\r\nHost: x\r\nbizarre\r\nContent-Length: 5\r\nCookie: a=1; k=zzz\r\n\r\nhello";
        let mut r = BufReader::new(&brut[..]);
        let q = lire_requete(&mut r).unwrap();
        assert_eq!(q.methode, "POST");
        assert_eq!(q.chemin, "/envoyer");
        assert_eq!(q.param("nom"), Some("photo été.jpg"));
        assert_eq!(q.param("k"), Some("abc"));
        assert_eq!(q.longueur, 5);
        assert_eq!(q.cookie_cle.as_deref(), Some("zzz"));
        let mut corps = String::new();
        r.read_to_string(&mut corps).unwrap();
        assert_eq!(corps, "hello");
        let mut c = std::io::Cursor::new(b"POST /cmd/ouvrir?k=abc&texte=https%3A%2F%2Fwww.netflix.com HTTP/1.1\r\nContent-Length: 0\r\n\r\n".to_vec());
        assert_eq!(lire_requete(&mut c).unwrap().param("texte"), Some("https://www.netflix.com"));
    }

    #[test]
    fn noms_surs() {
        assert_eq!(nom_recu("../../Windows/evil.exe"), "evil.exe");
        assert_eq!(nom_recu("../../etc/passwd"), "passwd");
        assert_eq!(nom_recu("C:\\a\\b:c.txt"), "b_c.txt");
        assert_eq!(nom_recu(".."), "fichier");
        assert_eq!(crate::secu_mdp::decoder_url("a%2"), "a%2");
        let d = std::env::temp_dir().join(format!("outils_libre_{}", nouvelle_cle()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(libre(&d, "a.txt"), d.join("a.txt"));
        std::fs::write(d.join("a.txt"), "").unwrap();
        assert_eq!(libre(&d, "a.txt"), d.join("a (2).txt"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn cles() {
        let (a, b) = (nouvelle_cle(), nouvelle_cle());
        assert_eq!(a.len(), 14);
        assert_ne!(a, b);
    }
}
