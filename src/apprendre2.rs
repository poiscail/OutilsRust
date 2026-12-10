//! Apprendre :
//! * 🔤 Alphabets du monde : grec, russe (cyrillique), japonais (hiragana, katakana), coréen, arabe, hébreu —
//!   tableau, quiz qui insiste sur les lettres ratées, ton prénom dans chaque écriture ;
//! * 🤟 Langue des signes française : l'alphabet (mains dessinées) et des mots de base, avec lien vers les vidéos ;
//! * 🧠 Jeux de mémoire du jour : suites de couleurs, chiffres, grille, visages et prénoms.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::time::{Duration, Instant};

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);
const OR: Color32 = Color32::from_rgb(250, 210, 90);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);

fn h(n: usize) -> usize {
    hasard(n as u64) as usize
}

fn melanger<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, h(i + 1));
    }
}

/// Ajoute les polices du système qui ont les écritures du monde (en secours, après celles d'Outils).
pub fn polices_du_monde(ctx: &egui::Context) {
    static FAIT: std::sync::Once = std::sync::Once::new();
    FAIT.call_once(|| {
        let candidats: &[&str] = if cfg!(windows) {
            &["C:\\Windows\\Fonts\\arial.ttf", "C:\\Windows\\Fonts\\malgun.ttf", "C:\\Windows\\Fonts\\YuGothM.ttc", "C:\\Windows\\Fonts\\msgothic.ttc", "C:\\Windows\\Fonts\\seguisym.ttf"]
        } else if cfg!(target_os = "android") {
            &["/system/fonts/NotoNaskhArabic-Regular.ttf", "/system/fonts/NotoSansHebrew-Regular.ttf", "/system/fonts/NotoSansCJK-Regular.ttc", "/system/fonts/DroidSansFallback.ttf"]
        } else {
            &["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf", "/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc", "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf"]
        };
        for (k, p) in candidats.iter().enumerate() {
            if let Ok(b) = std::fs::read(p) {
                ctx.add_font(egui::epaint::text::FontInsert::new(&format!("monde{k}"), egui::FontData::from_owned(b), vec![egui::epaint::text::InsertFontFamily { family: egui::FontFamily::Proportional, priority: egui::epaint::text::FontPriority::Lowest }]));
            }
        }
    });
}

// ===================================================================================================
// 🔤 Alphabets du monde
// ===================================================================================================

/// Une lettre : caractère(s) affiché(s), nom, prononciation en français.
#[derive(Clone, Copy, Debug)]
pub struct Lettre {
    pub c: &'static str,
    pub nom: &'static str,
    pub son: &'static str,
}

const fn l(c: &'static str, nom: &'static str, son: &'static str) -> Lettre {
    Lettre { c, nom, son }
}

pub const GREC: &[Lettre] = &[
    l("Α α", "alpha", "a"), l("Β β", "bêta", "b"), l("Γ γ", "gamma", "g"), l("Δ δ", "delta", "d"), l("Ε ε", "epsilon", "é"), l("Ζ ζ", "dzêta", "dz"),
    l("Η η", "êta", "è (i en grec moderne)"), l("Θ θ", "thêta", "th (comme « think » en anglais)"), l("Ι ι", "iota", "i"), l("Κ κ", "kappa", "k"), l("Λ λ", "lambda", "l"), l("Μ μ", "mu", "m"),
    l("Ν ν", "nu", "n"), l("Ξ ξ", "xi", "ks"), l("Ο ο", "omicron", "o"), l("Π π", "pi", "p"), l("Ρ ρ", "rhô", "r"), l("Σ σ ς", "sigma", "s (ς à la fin des mots)"),
    l("Τ τ", "tau", "t"), l("Υ υ", "upsilon", "u / i"), l("Φ φ", "phi", "f"), l("Χ χ", "khi", "kh (comme la jota espagnole)"), l("Ψ ψ", "psi", "ps"), l("Ω ω", "oméga", "ô"),
];

pub const RUSSE: &[Lettre] = &[
    l("А а", "a", "a"), l("Б б", "bé", "b"), l("В в", "vé", "v"), l("Г г", "gué", "g (dur)"), l("Д д", "dé", "d"), l("Е е", "ié", "ié"),
    l("Ё ё", "io", "io"), l("Ж ж", "jé", "j"), l("З з", "zé", "z"), l("И и", "i", "i"), l("Й й", "i bref", "y (comme « paille »)"), l("К к", "ka", "k"),
    l("Л л", "èl", "l"), l("М м", "èm", "m"), l("Н н", "èn", "n"), l("О о", "o", "o"), l("П п", "pé", "p"), l("Р р", "èr", "r roulé"),
    l("С с", "ès", "s"), l("Т т", "té", "t"), l("У у", "ou", "ou"), l("Ф ф", "èf", "f"), l("Х х", "kha", "kh (comme la jota espagnole)"), l("Ц ц", "tsé", "ts"),
    l("Ч ч", "tché", "tch"), l("Ш ш", "cha", "ch"), l("Щ щ", "chtcha", "chtch (ch mouillé)"), l("Ъ ъ", "signe dur", "pas de son : sépare"), l("Ы ы", "y", "i dur (entre i et ou)"), l("Ь ь", "signe mou", "pas de son : mouille la lettre d'avant"),
    l("Э э", "è", "è"), l("Ю ю", "iou", "iou"), l("Я я", "ia", "ia"),
];

pub const HIRAGANA: &[Lettre] = &[
    l("あ", "a", "a"), l("い", "i", "i"), l("う", "u", "ou"), l("え", "e", "é"), l("お", "o", "o"),
    l("か", "ka", "ka"), l("き", "ki", "ki"), l("く", "ku", "kou"), l("け", "ke", "ké"), l("こ", "ko", "ko"),
    l("さ", "sa", "sa"), l("し", "shi", "chi"), l("す", "su", "sou"), l("せ", "se", "sé"), l("そ", "so", "so"),
    l("た", "ta", "ta"), l("ち", "chi", "tchi"), l("つ", "tsu", "tsou"), l("て", "te", "té"), l("と", "to", "to"),
    l("な", "na", "na"), l("に", "ni", "ni"), l("ぬ", "nu", "nou"), l("ね", "ne", "né"), l("の", "no", "no"),
    l("は", "ha", "ha"), l("ひ", "hi", "hi"), l("ふ", "fu", "fou"), l("へ", "he", "hé"), l("ほ", "ho", "ho"),
    l("ま", "ma", "ma"), l("み", "mi", "mi"), l("む", "mu", "mou"), l("め", "me", "mé"), l("も", "mo", "mo"),
    l("や", "ya", "ya"), l("ゆ", "yu", "you"), l("よ", "yo", "yo"),
    l("ら", "ra", "ra (r léger, presque l)"), l("り", "ri", "ri"), l("る", "ru", "rou"), l("れ", "re", "ré"), l("ろ", "ro", "ro"),
    l("わ", "wa", "oua"), l("を", "wo", "o"), l("ん", "n", "n"),
];

pub const KATAKANA: &[Lettre] = &[
    l("ア", "a", "a"), l("イ", "i", "i"), l("ウ", "u", "ou"), l("エ", "e", "é"), l("オ", "o", "o"),
    l("カ", "ka", "ka"), l("キ", "ki", "ki"), l("ク", "ku", "kou"), l("ケ", "ke", "ké"), l("コ", "ko", "ko"),
    l("サ", "sa", "sa"), l("シ", "shi", "chi"), l("ス", "su", "sou"), l("セ", "se", "sé"), l("ソ", "so", "so"),
    l("タ", "ta", "ta"), l("チ", "chi", "tchi"), l("ツ", "tsu", "tsou"), l("テ", "te", "té"), l("ト", "to", "to"),
    l("ナ", "na", "na"), l("ニ", "ni", "ni"), l("ヌ", "nu", "nou"), l("ネ", "ne", "né"), l("ノ", "no", "no"),
    l("ハ", "ha", "ha"), l("ヒ", "hi", "hi"), l("フ", "fu", "fou"), l("ヘ", "he", "hé"), l("ホ", "ho", "ho"),
    l("マ", "ma", "ma"), l("ミ", "mi", "mi"), l("ム", "mu", "mou"), l("メ", "me", "mé"), l("モ", "mo", "mo"),
    l("ヤ", "ya", "ya"), l("ユ", "yu", "you"), l("ヨ", "yo", "yo"),
    l("ラ", "ra", "ra (r léger, presque l)"), l("リ", "ri", "ri"), l("ル", "ru", "rou"), l("レ", "re", "ré"), l("ロ", "ro", "ro"),
    l("ワ", "wa", "oua"), l("ヲ", "wo", "o"), l("ン", "n", "n"),
];

pub const COREEN: &[Lettre] = &[
    l("ㄱ", "giyeok", "g / k"), l("ㄴ", "nieun", "n"), l("ㄷ", "digeut", "d / t"), l("ㄹ", "rieul", "r / l"), l("ㅁ", "mieum", "m"), l("ㅂ", "bieup", "b / p"), l("ㅅ", "siot", "s"),
    l("ㅇ", "ieung", "muet au début, ng à la fin"), l("ㅈ", "jieut", "dj"), l("ㅊ", "chieut", "tch"), l("ㅋ", "kieuk", "k (souffle)"), l("ㅌ", "tieut", "t (souffle)"), l("ㅍ", "pieup", "p (souffle)"), l("ㅎ", "hieut", "h"),
    l("ㅏ", "a", "a"), l("ㅑ", "ya", "ya"), l("ㅓ", "eo", "o ouvert (comme « or »)"), l("ㅕ", "yeo", "yo ouvert"), l("ㅗ", "o", "o fermé"), l("ㅛ", "yo", "yo"), l("ㅜ", "u", "ou"), l("ㅠ", "yu", "you"), l("ㅡ", "eu", "eu"), l("ㅣ", "i", "i"),
];

/// Arabe : forme isolée, puis finale, initiale, médiane (« - » : la lettre ne s'attache pas à la suivante).
pub const ARABE: &[(Lettre, &str)] = &[
    (l("ا", "alif", "a long"), "ﺍ ﺎ - -"), (l("ب", "bā'", "b"), "ﺏ ﺐ ﺑ ﺒ"), (l("ت", "tā'", "t"), "ﺕ ﺖ ﺗ ﺘ"), (l("ث", "thā'", "th (comme « think »)"), "ﺙ ﺚ ﺛ ﺜ"),
    (l("ج", "jīm", "dj"), "ﺝ ﺞ ﺟ ﺠ"), (l("ح", "ḥā'", "h soufflé du fond de la gorge"), "ﺡ ﺢ ﺣ ﺤ"), (l("خ", "khā'", "kh (comme la jota espagnole)"), "ﺥ ﺦ ﺧ ﺨ"), (l("د", "dāl", "d"), "ﺩ ﺪ - -"),
    (l("ذ", "dhāl", "dh (comme « this »)"), "ﺫ ﺬ - -"), (l("ر", "rā'", "r roulé"), "ﺭ ﺮ - -"), (l("ز", "zāy", "z"), "ﺯ ﺰ - -"), (l("س", "sīn", "s"), "ﺱ ﺲ ﺳ ﺴ"),
    (l("ش", "shīn", "ch"), "ﺵ ﺶ ﺷ ﺸ"), (l("ص", "ṣād", "s appuyé"), "ﺹ ﺺ ﺻ ﺼ"), (l("ض", "ḍād", "d appuyé"), "ﺽ ﺾ ﺿ ﻀ"), (l("ط", "ṭā'", "t appuyé"), "ﻁ ﻂ ﻃ ﻄ"),
    (l("ظ", "ẓā'", "z appuyé"), "ﻅ ﻆ ﻇ ﻈ"), (l("ع", "'ayn", "son serré de la gorge"), "ﻉ ﻊ ﻋ ﻌ"), (l("غ", "ghayn", "r grasseyé (comme « Paris »)"), "ﻍ ﻎ ﻏ ﻐ"), (l("ف", "fā'", "f"), "ﻑ ﻒ ﻓ ﻔ"),
    (l("ق", "qāf", "k du fond de la gorge"), "ﻕ ﻖ ﻗ ﻘ"), (l("ك", "kāf", "k"), "ﻙ ﻚ ﻛ ﻜ"), (l("ل", "lām", "l"), "ﻝ ﻞ ﻟ ﻠ"), (l("م", "mīm", "m"), "ﻡ ﻢ ﻣ ﻤ"),
    (l("ن", "nūn", "n"), "ﻥ ﻦ ﻧ ﻨ"), (l("ه", "hā'", "h"), "ﻩ ﻪ ﻫ ﻬ"), (l("و", "wāw", "w / ou"), "ﻭ ﻮ - -"), (l("ي", "yā'", "y / i"), "ﻱ ﻲ ﻳ ﻴ"),
];

pub const HEBREU: &[Lettre] = &[
    l("א", "aleph", "muet (porte une voyelle)"), l("ב", "bet", "b / v"), l("ג", "guimel", "g"), l("ד", "dalet", "d"), l("ה", "hé", "h"), l("ו", "vav", "v / o / ou"),
    l("ז", "zayin", "z"), l("ח", "het", "kh"), l("ט", "tet", "t"), l("י", "yod", "y / i"), l("כ ך", "kaf", "k / kh (ך à la fin)"), l("ל", "lamed", "l"),
    l("מ ם", "mem", "m (ם à la fin)"), l("נ ן", "noun", "n (ן à la fin)"), l("ס", "samekh", "s"), l("ע", "ayin", "muet"), l("פ ף", "pé", "p / f (ף à la fin)"), l("צ ץ", "tsadi", "ts (ץ à la fin)"),
    l("ק", "qof", "k"), l("ר", "resh", "r"), l("ש", "shin", "ch / s"), l("ת", "tav", "t"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ecriture {
    Grec,
    Russe,
    Hiragana,
    Katakana,
    Coreen,
    Arabe,
    Hebreu,
}

impl Ecriture {
    pub const TOUTES: [Ecriture; 7] = [Ecriture::Grec, Ecriture::Russe, Ecriture::Hiragana, Ecriture::Katakana, Ecriture::Coreen, Ecriture::Arabe, Ecriture::Hebreu];
    pub fn nom(self) -> &'static str {
        match self {
            Ecriture::Grec => "Grec",
            Ecriture::Russe => "Russe",
            Ecriture::Hiragana => "Hiragana",
            Ecriture::Katakana => "Katakana",
            Ecriture::Coreen => "Coréen",
            Ecriture::Arabe => "Arabe",
            Ecriture::Hebreu => "Hébreu",
        }
    }
    pub fn lettres(self) -> Vec<Lettre> {
        match self {
            Ecriture::Grec => GREC.to_vec(),
            Ecriture::Russe => RUSSE.to_vec(),
            Ecriture::Hiragana => HIRAGANA.to_vec(),
            Ecriture::Katakana => KATAKANA.to_vec(),
            Ecriture::Coreen => COREEN.to_vec(),
            Ecriture::Arabe => ARABE.iter().map(|x| x.0).collect(),
            Ecriture::Hebreu => HEBREU.to_vec(),
        }
    }
    fn info(self) -> &'static str {
        match self {
            Ecriture::Grec => "L'alphabet grec a donné naissance au latin et au cyrillique : beaucoup de lettres te sembleront familières.",
            Ecriture::Russe => "Le cyrillique : attention aux faux amis ! Р se lit r, В se lit v, Н se lit n, С se lit s.",
            Ecriture::Hiragana => "Les hiragana écrivent les mots japonais et les terminaisons. Chaque signe est une syllabe.",
            Ecriture::Katakana => "Les katakana écrivent les mots venus d'ailleurs (コーヒー kōhī = café) et les prénoms étrangers.",
            Ecriture::Coreen => "Le hangeul : chaque bloc est une syllabe, faite d'une consonne et d'une voyelle (et parfois d'une consonne finale).",
            Ecriture::Arabe => "L'arabe s'écrit de droite à gauche, et chaque lettre change de forme selon sa place dans le mot.",
            Ecriture::Hebreu => "L'hébreu s'écrit de droite à gauche, sans voyelles le plus souvent. Cinq lettres ont une forme spéciale en fin de mot.",
        }
    }
}

/// Compose une syllabe coréenne (bloc) à partir d'une consonne et d'une voyelle de base.
pub fn syllabe_coreenne(consonne: &str, voyelle: &str) -> Option<char> {
    const INITIALES: [&str; 19] = ["ㄱ", "ㄲ", "ㄴ", "ㄷ", "ㄸ", "ㄹ", "ㅁ", "ㅂ", "ㅃ", "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅉ", "ㅊ", "ㅋ", "ㅌ", "ㅍ", "ㅎ"];
    const VOYELLES: [&str; 21] = ["ㅏ", "ㅐ", "ㅑ", "ㅒ", "ㅓ", "ㅔ", "ㅕ", "ㅖ", "ㅗ", "ㅘ", "ㅙ", "ㅚ", "ㅛ", "ㅜ", "ㅝ", "ㅞ", "ㅟ", "ㅠ", "ㅡ", "ㅢ", "ㅣ"];
    let i = INITIALES.iter().position(|x| *x == consonne)?;
    let v = VOYELLES.iter().position(|x| *x == voyelle)?;
    char::from_u32(0xAC00 + (i as u32 * 21 + v as u32) * 28)
}

/// Écrit un prénom français dans une écriture (approximation phonétique simple).
pub fn transcrire(prenom: &str, e: Ecriture) -> String {
    let p = crate::jeux_mots::sans_accents(prenom).to_lowercase();
    match e {
        Ecriture::Grec | Ecriture::Russe => {
            let grec = e == Ecriture::Grec;
            let regles: &[(&str, &str, &str)] = &[
                ("ch", "Σ", "Ш"), ("ou", "Ου", "У"), ("eau", "Ο", "О"), ("au", "Ο", "О"), ("ph", "Φ", "Ф"), ("th", "Θ", "Т"), ("gn", "Νι", "Нь"), ("qu", "Κ", "К"), ("ai", "Ε", "Э"), ("ei", "Ε", "Э"), ("an", "Αν", "Ан"), ("en", "Αν", "Ан"), ("on", "Ον", "Он"), ("in", "Ιν", "Ин"),
                ("a", "Α", "А"), ("b", "Μπ", "Б"), ("c", "Κ", "К"), ("d", "Ντ", "Д"), ("e", "Ε", "Е"), ("f", "Φ", "Ф"), ("g", "Γκ", "Г"), ("h", "", ""), ("i", "Ι", "И"), ("j", "Ζ", "Ж"), ("k", "Κ", "К"), ("l", "Λ", "Л"), ("m", "Μ", "М"),
                ("n", "Ν", "Н"), ("o", "Ο", "О"), ("p", "Π", "П"), ("q", "Κ", "К"), ("r", "Ρ", "Р"), ("s", "Σ", "С"), ("t", "Τ", "Т"), ("u", "Υ", "Ю"), ("v", "Β", "В"), ("w", "Ου", "В"), ("x", "Ξ", "Кс"), ("y", "Ι", "И"), ("z", "Ζ", "З"),
            ];
            let mut r = String::new();
            let mut i = 0;
            let b = p.as_bytes();
            while i < b.len() {
                if let Some((s, g, c)) = regles.iter().find(|(s, _, _)| p[i..].starts_with(s)) {
                    let t = if grec { *g } else { *c };
                    // majuscule au début seulement
                    if r.is_empty() {
                        r.push_str(t);
                    } else {
                        r.push_str(&t.to_lowercase());
                    }
                    i += s.len();
                } else {
                    i += 1;
                }
            }
            if grec && r.ends_with('σ') {
                r.pop();
                r.push('ς');
            }
            r
        }
        Ecriture::Katakana | Ecriture::Hiragana => {
            // découpe en syllabes consonne + voyelle à la japonaise
            let table = if e == Ecriture::Katakana { KATAKANA } else { HIRAGANA };
            let voy = |c: char| "aiueo".contains(c);
            let p = p.replace("ou", "u").replace("ch", "sh").replace("eau", "o").replace("au", "o").replace('é', "e").replace('l', "r").replace('v', "b").replace("qu", "k").replace('c', "k").replace('j', "j").replace('y', "i").replace('x', "ks").replace('g', "g");
            let ch: Vec<char> = p.chars().collect();
            let mut r = String::new();
            let mut i = 0;
            while i < ch.len() {
                let c = ch[i];
                let (syll, n) = if voy(c) {
                    (c.to_string(), 1)
                } else if i + 1 < ch.len() && voy(ch[i + 1]) {
                    (format!("{c}{}", ch[i + 1]), 2)
                } else if i + 2 < ch.len() && ch[i + 1] == 'h' && voy(ch[i + 2]) {
                    (format!("{c}h{}", ch[i + 2]), 3)
                } else if c == 'n' {
                    ("n".to_string(), 1)
                } else {
                    // consonne seule : on ajoute « u » (« o » après t et d)
                    (format!("{c}{}", if c == 't' || c == 'd' { 'o' } else { 'u' }), 1)
                };
                let syll = match syll.as_str() {
                    "si" => "shi".to_string(),
                    "ti" => "chi".to_string(),
                    "tu" => "tsu".to_string(),
                    "hu" => "fu".to_string(),
                    "fa" | "fi" | "fe" | "fo" => format!("fu{}", &syll[1..]),
                    "di" => "ji".to_string(),
                    "du" => "zu".to_string(),
                    "zi" => "ji".to_string(),
                    _ => syll,
                };
                // syllabes voisées : on prend la sourde (simplification) et on ajoute le ゛
                let (base, son) = match syll.chars().next() {
                    Some('g') => (format!("k{}", &syll[1..]), true),
                    Some('z') => (format!("s{}", &syll[1..]), true),
                    Some('j') => ("shi".to_string() + &syll[1..].replace('i', ""), true),
                    Some('d') => (format!("t{}", &syll[1..]), true),
                    Some('b') => (format!("h{}", &syll[1..]), true),
                    _ => (syll.clone(), false),
                };
                let base = if base.starts_with("shi") && base.len() > 3 { "shi".to_string() } else { base };
                if let Some(lt) = table.iter().find(|x| x.nom == base) {
                    r.push_str(lt.c);
                    if son {
                        r.push('\u{3099}');
                    }
                } else if base.starts_with("fu") && base.len() == 3 {
                    r.push_str(table.iter().find(|x| x.nom == "fu").map(|x| x.c).unwrap_or(""));
                } else {
                    let v = base.chars().last().unwrap_or('u').to_string();
                    if let Some(lt) = table.iter().find(|x| x.nom == v) {
                        r.push_str(lt.c);
                    }
                }
                i += n;
            }
            // normalise le ゛ combinant en caractère précomposé quand il existe
            r.chars().fold(String::new(), |mut acc, c| {
                if c == '\u{3099}' {
                    if let Some(prev) = acc.pop() {
                        let comp = char::from_u32(prev as u32 + 1).filter(|_| "かきくけこさしすせそたちつてとはひふへほカキクケコサシスセソタチツテトハヒフヘホ".contains(prev));
                        acc.push(comp.unwrap_or(prev));
                    }
                } else {
                    acc.push(c);
                }
                acc
            })
        }
        _ => String::new(),
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Progres {
    /// lettre → (bonnes réponses d'affilée, erreurs)
    scores: HashMap<String, (u32, u32)>,
}

#[derive(PartialEq)]
enum VueAlpha {
    Tableau,
    Quiz,
    Prenom,
}

pub struct Alphabets {
    e: Ecriture,
    vue: VueAlpha,
    p: Progres,
    question: Option<(usize, Vec<usize>, bool)>,
    reponse: Option<(usize, bool)>,
    choisie: Option<usize>,
    prenom: String,
    consonne: usize,
    voyelle: usize,
    serie: u32,
}

impl Alphabets {
    pub fn new() -> Self {
        Alphabets { e: Ecriture::Grec, vue: VueAlpha::Tableau, p: charger("alphabets"), question: None, reponse: None, choisie: None, prenom: String::new(), consonne: 0, voyelle: 14, serie: 0 }
    }

    fn cle(&self, k: usize) -> String {
        format!("{:?}:{}", self.e, self.e.lettres()[k].nom)
    }

    /// Nouvelle question : les lettres peu sues reviennent plus souvent.
    fn poser(&mut self) {
        let l = self.e.lettres();
        let poids: Vec<f32> = (0..l.len()).map(|k| {
            let (bon, faux) = self.p.scores.get(&self.cle(k)).copied().unwrap_or((0, 0));
            (1.0 + faux as f32) / (1.0 + bon as f32 * 1.5)
        }).collect();
        let total: f32 = poids.iter().sum();
        let mut x = hasard(1_000_000) as f32 / 1_000_000.0 * total;
        let mut q = 0;
        for (k, w) in poids.iter().enumerate() {
            x -= w;
            if x <= 0.0 {
                q = k;
                break;
            }
        }
        let mut choix = vec![q];
        while choix.len() < 4.min(l.len()) {
            let c = h(l.len());
            if !choix.contains(&c) && l[c].son != l[q].son {
                choix.push(c);
            }
        }
        melanger(&mut choix);
        self.question = Some((q, choix, hasard(2) == 0));
        self.reponse = None;
    }

    fn sue(&self, k: usize) -> bool {
        self.p.scores.get(&self.cle(k)).is_some_and(|s| s.0 >= 3)
    }
}

impl Outil for Alphabets {
    fn nom(&self) -> &'static str {
        "🔤 Alphabets du monde"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        polices_du_monde(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            for e in Ecriture::TOUTES {
                if ui.selectable_label(self.e == e, RichText::new(e.nom()).size(16.0)).clicked() {
                    self.e = e;
                    self.question = None;
                    self.choisie = None;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (v, n) in [(VueAlpha::Tableau, "📋 Les lettres"), (VueAlpha::Quiz, "❓ Quiz"), (VueAlpha::Prenom, "✍ Mon prénom")] {
                if ui.selectable_label(self.vue == v, n).clicked() {
                    self.vue = v;
                }
            }
            let l = self.e.lettres();
            let sues = (0..l.len()).filter(|k| self.sue(*k)).count();
            ui.add(egui::ProgressBar::new(sues as f32 / l.len() as f32).text(format!("{sues}/{} lettres sues", l.len())).desired_width(200.0));
        });
        ui.weak(self.e.info());
        ui.separator();
        let lettres = self.e.lettres();
        match self.vue {
            VueAlpha::Tableau => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if self.e == Ecriture::Coreen {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Fabrique une syllabe :");
                            egui::ComboBox::from_id_salt("cons").selected_text(COREEN[self.consonne].c).show_ui(ui, |ui| {
                                for k in 0..14 {
                                    ui.selectable_value(&mut self.consonne, k, format!("{} {}", COREEN[k].c, COREEN[k].son));
                                }
                            });
                            ui.label("+");
                            egui::ComboBox::from_id_salt("voy").selected_text(COREEN[self.voyelle].c).show_ui(ui, |ui| {
                                for k in 14..COREEN.len() {
                                    ui.selectable_value(&mut self.voyelle, k, format!("{} {}", COREEN[k].c, COREEN[k].son));
                                }
                            });
                            if let Some(s) = syllabe_coreenne(COREEN[self.consonne].c, COREEN[self.voyelle].c) {
                                ui.label(RichText::new(format!("= {s}")).size(40.0).color(OR));
                                let son = format!("{}{}", COREEN[self.consonne].son.split(' ').next().unwrap_or(""), COREEN[self.voyelle].son.split(' ').next().unwrap_or(""));
                                ui.label(format!("« {} »", if self.consonne == 7 { COREEN[self.voyelle].son.split(' ').next().unwrap_or("").to_string() } else { son }));
                            }
                        });
                    }
                    let larg = 150.0;
                    let par_ligne = ((ui.available_width() / (larg + 8.0)) as usize).max(1);
                    for ligne in (0..lettres.len()).collect::<Vec<_>>().chunks(par_ligne) {
                        ui.horizontal_wrapped(|ui| {
                            for k in ligne {
                                let lt = lettres[*k];
                                let sue = self.sue(*k);
                                let (r, p) = ui.allocate_painter(Vec2::new(larg, 118.0), Sense::click());
                                let fond = if self.choisie == Some(*k) { ROSE.gamma_multiply(0.4) } else if sue { Color32::from_rgb(40, 80, 50) } else { ui.visuals().faint_bg_color };
                                p.rect_filled(r.rect.shrink(2.0), 8.0, fond);
                                p.text(r.rect.center_top() + Vec2::new(0.0, 40.0), Align2::CENTER_CENTER, lt.c, FontId::proportional(40.0), ui.visuals().strong_text_color());
                                p.text(r.rect.center_top() + Vec2::new(0.0, 80.0), Align2::CENTER_CENTER, lt.nom, FontId::proportional(14.0), OR);
                                p.text(r.rect.center_top() + Vec2::new(0.0, 100.0), Align2::CENTER_CENTER, lt.son.split(" (").next().unwrap_or(""), FontId::proportional(12.0), Color32::GRAY);
                                if r.clicked() {
                                    self.choisie = Some(*k);
                                }
                            }
                        });
                    }
                });
                if let Some(k) = self.choisie {
                    let lt = lettres[k];
                    egui::Window::new(lt.nom).collapsible(false).resizable(false).anchor(Align2::RIGHT_BOTTOM, Vec2::new(-12.0, -12.0)).show(ui.ctx(), |ui| {
                        ui.label(RichText::new(lt.c).size(80.0));
                        ui.label(RichText::new(format!("Se prononce : {}", lt.son)).size(16.0));
                        if self.e == Ecriture::Arabe {
                            let formes: Vec<&str> = ARABE[k].1.split(' ').collect();
                            ui.horizontal_wrapped(|ui| {
                                for (n, f) in ["isolée", "à la fin", "au début", "au milieu"].iter().zip(formes) {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(if f == "-" { "—" } else { f }).size(36.0));
                                        ui.weak(*n);
                                    });
                                }
                            });
                        }
                        if ui.button("Fermer").clicked() {
                            self.choisie = None;
                        }
                    });
                }
            }
            VueAlpha::Quiz => {
                if self.question.is_none() {
                    self.poser();
                }
                let Some((q, choix, inverse)) = self.question.clone() else { return };
                ui.label(RichText::new(format!("🔥 {} bonnes réponses d'affilée", self.serie)).color(OR));
                if inverse {
                    ui.label(RichText::new(format!("Quelle lettre se prononce « {} » ?", lettres[q].son.split(" (").next().unwrap_or(""))).size(22.0));
                } else {
                    ui.label(RichText::new(lettres[q].c).size(90.0));
                    ui.label("Comment se prononce cette lettre ?");
                }
                ui.horizontal_wrapped(|ui| {
                    for c in &choix {
                        let txt = if inverse { RichText::new(lettres[*c].c).size(40.0) } else { RichText::new(lettres[*c].son.split(" (").next().unwrap_or("")).size(20.0) };
                        let mut b = egui::Button::new(txt).min_size(Vec2::new(120.0, 64.0));
                        if let Some((r, _)) = self.reponse {
                            if *c == q {
                                b = b.fill(Color32::from_rgb(50, 130, 70));
                            } else if *c == r {
                                b = b.fill(Color32::from_rgb(150, 50, 60));
                            }
                        }
                        if ui.add(b).clicked() && self.reponse.is_none() {
                            let ok = *c == q;
                            let cle = self.cle(q);
                            let s = self.p.scores.entry(cle).or_insert((0, 0));
                            if ok {
                                s.0 += 1;
                                self.serie += 1;
                            } else {
                                s.0 = 0;
                                s.1 += 1;
                                self.serie = 0;
                            }
                            self.reponse = Some((*c, ok));
                            enregistrer("alphabets", &self.p);
                        }
                    }
                });
                if let Some((_, ok)) = self.reponse {
                    ui.label(RichText::new(if ok { "✅ Bravo !".to_string() } else { format!("❌ C'était {} : « {} » ({})", lettres[q].c, lettres[q].son, lettres[q].nom) }).size(18.0).color(if ok { VERT } else { ROSE }));
                    if ui.button(RichText::new("Suivante ▶").size(18.0)).clicked() {
                        self.poser();
                    }
                }
            }
            VueAlpha::Prenom => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Ton prénom :");
                    ui.add(egui::TextEdit::singleline(&mut self.prenom).font(egui::TextStyle::Heading).desired_width(200.0));
                });
                if !self.prenom.trim().is_empty() {
                    for e in [Ecriture::Grec, Ecriture::Russe, Ecriture::Katakana] {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(e.nom()).size(16.0));
                            ui.label(RichText::new(transcrire(&self.prenom, e)).size(40.0).color(OR));
                        });
                    }
                    ui.weak("Transcription simplifiée, d'après la prononciation française. En japonais, les prénoms étrangers s'écrivent en katakana.");
                }
            }
        }
    }
}

// ===================================================================================================
// 🤟 Langue des signes française (LSF)
// ===================================================================================================

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Doigt {
    Tendu,
    Plie,
    Ferme,
    Crochet,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pouce {
    Cote,
    Contre,
    Replie,
    Touche,
    Haut,
}

/// Forme de main : index, majeur, annulaire, auriculaire, pouce, rotation (degrés), doigts écartés,
/// mouvement (texte), forme spéciale (C, O).
#[derive(Clone, Copy, Debug)]
pub struct Forme {
    pub doigts: [Doigt; 4],
    pub pouce: Pouce,
    pub rotation: f32,
    pub ecartes: bool,
    pub special: Option<char>,
    pub croises: bool,
}

const T: Doigt = Doigt::Tendu;
const F: Doigt = Doigt::Ferme;
const P: Doigt = Doigt::Plie;
const K: Doigt = Doigt::Crochet;

const fn f(doigts: [Doigt; 4], pouce: Pouce, rotation: f32, ecartes: bool) -> Forme {
    Forme { doigts, pouce, rotation, ecartes, special: None, croises: false }
}

/// Alphabet dactylologique de la LSF : forme, description, à vérifier en vidéo (dessin moins sûr).
pub fn lettre_lsf(c: char) -> (Forme, &'static str, bool) {
    match c {
        'A' => (f([F, F, F, F], Pouce::Contre, 0.0, false), "Poing fermé, le pouce tendu le long de l'index.", false),
        'B' => (f([T, T, T, T], Pouce::Replie, 0.0, false), "Main à plat, doigts serrés vers le haut, pouce replié dans la paume.", false),
        'C' => (Forme { special: Some('C'), ..f([P, P, P, P], Pouce::Cote, 0.0, false) }, "La main forme un C, vue de côté.", false),
        'D' => (f([T, P, P, P], Pouce::Touche, 0.0, false), "Index tendu vers le haut, les autres doigts font un rond avec le pouce.", false),
        'E' => (f([P, P, P, P], Pouce::Replie, 0.0, false), "Tous les doigts pliés, le bout des doigts au-dessus du pouce replié.", false),
        'F' => (f([P, T, T, T], Pouce::Touche, 0.0, true), "L'index touche le pouce (un rond), les trois autres doigts tendus et écartés.", false),
        'G' => (f([T, F, F, F], Pouce::Cote, 90.0, false), "Poing de côté, index tendu vers l'avant, pouce tendu parallèle.", true),
        'H' => (f([T, T, F, F], Pouce::Replie, 90.0, false), "Index et majeur tendus serrés, à l'horizontale.", false),
        'I' => (f([F, F, F, T], Pouce::Replie, 0.0, false), "Poing fermé, auriculaire (petit doigt) tendu vers le haut.", false),
        'J' => (f([F, F, F, T], Pouce::Replie, 0.0, false), "Comme I, puis le petit doigt dessine un J dans l'air.", false),
        'K' => (f([T, T, F, F], Pouce::Touche, 0.0, true), "Index et majeur tendus en V, le pouce touche le majeur.", true),
        'L' => (f([T, F, F, F], Pouce::Cote, 0.0, false), "Pouce et index tendus en forme de L.", false),
        'M' => (f([T, T, T, F], Pouce::Replie, 180.0, false), "Main tournée vers le bas, trois doigts (index, majeur, annulaire) tendus.", true),
        'N' => (f([T, T, F, F], Pouce::Replie, 180.0, false), "Main tournée vers le bas, deux doigts (index et majeur) tendus.", true),
        'O' => (Forme { special: Some('O'), ..f([P, P, P, P], Pouce::Touche, 0.0, false) }, "Tous les doigts arrondis touchent le pouce : un O.", false),
        'P' => (f([T, T, F, F], Pouce::Touche, 150.0, true), "Comme K, mais tourné vers le bas.", true),
        'Q' => (f([T, F, F, F], Pouce::Cote, 180.0, false), "Pouce et index tendus vers le bas.", true),
        'R' => (Forme { croises: true, ..f([T, T, F, F], Pouce::Replie, 0.0, false) }, "Index et majeur tendus et croisés.", false),
        'S' => (f([F, F, F, F], Pouce::Replie, 0.0, false), "Poing fermé, le pouce passe devant les doigts.", false),
        'T' => (f([P, F, F, F], Pouce::Haut, 0.0, false), "Poing, index plié, le pouce dressé contre l'index.", true),
        'U' => (f([T, T, F, F], Pouce::Replie, 0.0, false), "Index et majeur tendus et serrés vers le haut.", false),
        'V' => (f([T, T, F, F], Pouce::Replie, 0.0, true), "Index et majeur tendus et écartés : un V.", false),
        'W' => (f([T, T, T, F], Pouce::Replie, 0.0, true), "Index, majeur et annulaire tendus et écartés.", false),
        'X' => (f([K, F, F, F], Pouce::Replie, 0.0, false), "Poing, l'index plié en crochet.", false),
        'Y' => (f([F, F, F, T], Pouce::Cote, 0.0, false), "Pouce et petit doigt tendus, les autres fermés.", false),
        _ => (f([T, F, F, F], Pouce::Replie, 0.0, false), "L'index tendu dessine un Z dans l'air.", false),
    }
}

/// Dessine une main simplifiée (paume face à toi).
pub fn dessiner_main(p: &egui::Painter, centre: Pos2, taille: f32, m: &Forme) {
    let peau = Color32::from_rgb(240, 196, 160);
    let contour = Stroke::new(2.0f32, Color32::from_rgb(150, 100, 70));
    let rot = m.rotation.to_radians();
    let tourner = |v: Vec2| Vec2::new(v.x * rot.cos() - v.y * rot.sin(), v.x * rot.sin() + v.y * rot.cos());
    let pt = |x: f32, y: f32| centre + tourner(Vec2::new(x, y) * taille);
    if let Some(s) = m.special {
        // C ou O : un arc de main vu de côté
        let ouverture = if s == 'C' { 0.9 } else { 0.15 };
        let n = 24;
        let mut pts = vec![];
        for k in 0..=n {
            let a = ouverture + (2.0 * PI - 2.0 * ouverture) * k as f32 / n as f32;
            pts.push(centre + Vec2::new(a.cos() * 0.45, -a.sin() * 0.45) * taille);
        }
        p.add(egui::Shape::line(pts.clone(), Stroke::new(taille * 0.26, Color32::from_rgb(150, 100, 70))));
        p.add(egui::Shape::line(pts, Stroke::new(taille * 0.22, peau)));
        p.rect_filled(Rect::from_min_size(centre + Vec2::new(0.25, 0.3) * taille, Vec2::new(0.35, 0.5) * taille), taille * 0.1, peau);
        return;
    }
    // paume
    let paume = [pt(-0.32, -0.05), pt(0.32, -0.05), pt(0.3, 0.45), pt(-0.28, 0.45)];
    p.add(egui::Shape::convex_polygon(paume.to_vec(), peau, contour));
    // poignet
    p.add(egui::Shape::convex_polygon(vec![pt(-0.22, 0.45), pt(0.22, 0.45), pt(0.2, 0.75), pt(-0.2, 0.75)], peau, contour));
    // doigts : index à droite (main droite vue de face, paume vers soi : on dessine la main droite de celui qui signe vue par l'autre)
    let bases = [-0.24f32, -0.08, 0.08, 0.24];
    let longueurs = [0.55f32, 0.62, 0.57, 0.45];
    for (k, d) in m.doigts.iter().enumerate() {
        let mut x = bases[k];
        let ecart = if m.ecartes { (k as f32 - 1.5) * 0.12 } else { 0.0 };
        if m.croises && k == 1 {
            x = bases[0] + 0.03;
        }
        let l = longueurs[k];
        let (bout, larg) = match d {
            Doigt::Tendu => (Vec2::new(x + ecart, -0.05 - l), 0.14),
            Doigt::Plie => (Vec2::new(x, -0.05 - l * 0.45), 0.15),
            Doigt::Crochet => (Vec2::new(x + 0.05, -0.05 - l * 0.55), 0.14),
            Doigt::Ferme => (Vec2::new(x, 0.05), 0.15),
        };
        let base = Vec2::new(x, -0.02);
        let a = pt(base.x, base.y);
        let b = pt(bout.x, bout.y);
        p.line_segment([a, b], Stroke::new(taille * larg + 3.0, Color32::from_rgb(150, 100, 70)));
        p.line_segment([a, b], Stroke::new(taille * larg, peau));
        if *d == Doigt::Crochet {
            let c = pt(bout.x + 0.1, bout.y + 0.12);
            p.line_segment([b, c], Stroke::new(taille * larg + 3.0, Color32::from_rgb(150, 100, 70)));
            p.line_segment([b, c], Stroke::new(taille * larg, peau));
        }
        if *d == Doigt::Ferme {
            p.circle_stroke(pt(x, 0.02), taille * 0.07, Stroke::new(1.5f32, Color32::from_rgb(150, 100, 70)));
        }
        if *d == Doigt::Plie {
            // ongle visible : doigt replié vers l'avant
            p.circle_filled(b, taille * 0.05, Color32::from_rgb(250, 215, 200));
        }
    }
    // pouce (côté gauche de l'image)
    let base = Vec2::new(-0.3, 0.25);
    let bout = match m.pouce {
        Pouce::Cote => Vec2::new(-0.68, -0.05),
        Pouce::Contre => Vec2::new(-0.36, -0.2),
        Pouce::Replie => Vec2::new(0.05, 0.12),
        Pouce::Touche => Vec2::new(-0.12, -0.38),
        Pouce::Haut => Vec2::new(-0.24, -0.38),
    };
    let (a, b) = (pt(base.x, base.y), pt(bout.x, bout.y));
    p.line_segment([a, b], Stroke::new(taille * 0.17 + 3.0, Color32::from_rgb(150, 100, 70)));
    p.line_segment([a, b], Stroke::new(taille * 0.17, peau));
}

/// Mots de base : mot, astuce pour s'en souvenir (vide si on préfère renvoyer à la vidéo).
pub const MOTS_LSF: &[(&str, &str)] = &[
    ("bonjour", ""), ("merci", "La main à plat part du menton et s'avance vers la personne."), ("s'il vous plaît", ""), ("oui", ""), ("non", ""), ("au revoir", ""),
    ("pardon", ""), ("ça va", ""), ("maman", ""), ("papa", ""), ("manger", "Les doigts réunis viennent plusieurs fois vers la bouche."), ("boire", "La main en forme de verre bascule vers la bouche."),
    ("dormir", ""), ("aimer", ""), ("ami", ""), ("maison", "Les deux mains forment un toit."), ("école", ""), ("travail", ""), ("aider", ""), ("comprendre", ""),
    ("eau", ""), ("chat", "Le pouce et l'index tirent des moustaches sur la joue."), ("chien", ""), ("sourd", ""), ("entendant", ""), ("signer", ""),
];

pub struct LangueDesSignes {
    vue: u8,
    lettre: char,
    mot: String,
    quiz: Option<(char, Vec<char>)>,
    rep: Option<char>,
    score: (u32, u32),
    epeler: Option<(Vec<char>, usize, Instant)>,
}

impl LangueDesSignes {
    pub fn new() -> Self {
        LangueDesSignes { vue: 0, lettre: 'A', mot: String::new(), quiz: None, rep: None, score: (0, 0), epeler: None }
    }

    fn poser(&mut self) {
        let l = (b'A' + h(26) as u8) as char;
        let mut choix = vec![l];
        while choix.len() < 4 {
            let c = (b'A' + h(26) as u8) as char;
            if !choix.contains(&c) {
                choix.push(c);
            }
        }
        melanger(&mut choix);
        self.quiz = Some((l, choix));
        self.rep = None;
    }
}

pub fn lien_elix(mot: &str) -> String {
    format!("https://dico.elix-lsf.fr/dictionnaire/{}", mot.replace(' ', "%20").replace('\'', "%27"))
}

impl Outil for LangueDesSignes {
    fn nom(&self) -> &'static str {
        "🤟 Langue des signes"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (k, n) in ["🔤 L'alphabet", "✋ Épeler un mot", "❓ Quiz", "💬 Mots de base"].iter().enumerate() {
                if ui.selectable_label(self.vue == k as u8, RichText::new(*n).size(16.0)).clicked() {
                    self.vue = k as u8;
                }
            }
        });
        ui.weak("Langue des signes française (LSF). La main est dessinée comme tu la vois en face de toi. Les dessins sont simplifiés : pour le mouvement exact, regarde les vidéos du dictionnaire Elix.");
        ui.separator();
        match self.vue {
            0 => {
                ui.horizontal_wrapped(|ui| {
                    for c in 'A'..='Z' {
                        if ui.selectable_label(self.lettre == c, RichText::new(c.to_string()).size(20.0).strong()).clicked() {
                            self.lettre = c;
                        }
                    }
                });
                let (forme, desc, verifier) = lettre_lsf(self.lettre);
                // téléphone : l'explication passe sous la main dessinée
                ui.with_layout(if ui.available_width() < 600.0 { egui::Layout::top_down(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) }, |ui| {
                    let (r, p) = ui.allocate_painter(Vec2::splat(260.0), Sense::hover());
                    p.rect_filled(r.rect, 12.0, Color32::from_rgb(230, 240, 250));
                    dessiner_main(&p, r.rect.center() + Vec2::new(0.0, 20.0), 170.0, &forme);
                    if matches!(self.lettre, 'J' | 'Z') {
                        p.text(r.rect.right_top() + Vec2::new(-30.0, 30.0), Align2::CENTER_CENTER, if self.lettre == 'J' { "⤵" } else { "Z" }, FontId::proportional(40.0), ROSE);
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(self.lettre.to_string()).size(70.0).strong().color(OR));
                        ui.label(RichText::new(desc).size(17.0));
                        if verifier {
                            ui.colored_label(ROSE, "Dessin approximatif : vérifie cette lettre en vidéo.");
                        }
                        if ui.button("🎬 Voir l'alphabet en vidéo (Elix)").clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(lien_elix("alphabet")));
                        }
                    });
                });
            }
            1 => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Mot ou prénom :");
                    ui.add(egui::TextEdit::singleline(&mut self.mot).font(egui::TextStyle::Heading).desired_width(220.0));
                    if ui.button("▶ Épeler").clicked() {
                        let l: Vec<char> = crate::jeux_mots::sans_accents(&self.mot).chars().filter(|c| c.is_ascii_uppercase()).collect();
                        if !l.is_empty() {
                            self.epeler = Some((l, 0, Instant::now()));
                        }
                    }
                });
                if let Some((l, k, t)) = &mut self.epeler {
                    if t.elapsed() > Duration::from_millis(1300) && *k + 1 < l.len() {
                        *k += 1;
                        *t = Instant::now();
                    }
                    ui.ctx().request_repaint_after(Duration::from_millis(100));
                    let c = l[*k];
                    ui.horizontal_wrapped(|ui| {
                        for (i, x) in l.iter().enumerate() {
                            ui.label(RichText::new(x.to_string()).size(28.0).color(if i == *k { OR } else { Color32::GRAY }));
                        }
                    });
                    let (r, p) = ui.allocate_painter(Vec2::splat(260.0), Sense::hover());
                    p.rect_filled(r.rect, 12.0, Color32::from_rgb(230, 240, 250));
                    dessiner_main(&p, r.rect.center() + Vec2::new(0.0, 20.0), 170.0, &lettre_lsf(c).0);
                }
            }
            2 => {
                if self.quiz.is_none() {
                    self.poser();
                }
                let (l, choix) = self.quiz.clone().unwrap();
                ui.label(format!("Score : {} / {}", self.score.0, self.score.1));
                ui.label(RichText::new("Quelle lettre est signée ?").size(20.0));
                let (r, p) = ui.allocate_painter(Vec2::splat(240.0), Sense::hover());
                p.rect_filled(r.rect, 12.0, Color32::from_rgb(230, 240, 250));
                dessiner_main(&p, r.rect.center() + Vec2::new(0.0, 20.0), 160.0, &lettre_lsf(l).0);
                ui.horizontal_wrapped(|ui| {
                    for c in choix {
                        let mut b = egui::Button::new(RichText::new(c.to_string()).size(30.0)).min_size(Vec2::new(70.0, 60.0));
                        if let Some(rp) = self.rep {
                            if c == l {
                                b = b.fill(Color32::from_rgb(50, 130, 70));
                            } else if c == rp {
                                b = b.fill(Color32::from_rgb(150, 50, 60));
                            }
                        }
                        if ui.add(b).clicked() && self.rep.is_none() {
                            self.rep = Some(c);
                            self.score.1 += 1;
                            if c == l {
                                self.score.0 += 1;
                            }
                        }
                    }
                });
                if self.rep.is_some() {
                    ui.label(lettre_lsf(l).1);
                    if ui.button("Suivante ▶").clicked() {
                        self.poser();
                    }
                }
            }
            _ => {
                ui.label("Clique un mot pour le voir signé en vidéo dans le dictionnaire Elix (LSF).");
                egui::Grid::new("mots_lsf").striped(true).num_columns(2).show(ui, |ui| {
                    for (m, astuce) in MOTS_LSF {
                        if ui.button(RichText::new(format!("🎬 {m}")).size(16.0)).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(lien_elix(m)));
                        }
                        ui.label(*astuce);
                        ui.end_row();
                    }
                });
            }
        }
    }
}

// ===================================================================================================
// 🧠 Jeux de mémoire du jour
// ===================================================================================================

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum JeuMemoire {
    Suites,
    Chiffres,
    Grille,
    Visages,
}

impl JeuMemoire {
    pub const TOUS: [JeuMemoire; 4] = [JeuMemoire::Suites, JeuMemoire::Chiffres, JeuMemoire::Grille, JeuMemoire::Visages];
    fn nom(self) -> &'static str {
        match self {
            JeuMemoire::Suites => "🟥 Suites de couleurs",
            JeuMemoire::Chiffres => "🔢 Chiffres",
            JeuMemoire::Grille => "🔳 Grille",
            JeuMemoire::Visages => "🙂 Visages et prénoms",
        }
    }
    fn regle(self) -> &'static str {
        match self {
            JeuMemoire::Suites => "Regarde les cases s'allumer, puis clique-les dans le même ordre. Une de plus à chaque tour.",
            JeuMemoire::Chiffres => "Retiens le nombre affiché, puis tape-le. Un chiffre de plus à chaque réussite.",
            JeuMemoire::Grille => "Retiens les cases allumées, puis clique-les (dans n'importe quel ordre).",
            JeuMemoire::Visages => "Retiens le prénom de chaque visage, puis retrouve qui est qui.",
        }
    }
}

pub const PRENOMS: &[&str] = &["Léa", "Hugo", "Chloé", "Lucas", "Manon", "Nathan", "Inès", "Louis", "Jade", "Gabriel", "Emma", "Arthur", "Zoé", "Jules", "Lina", "Adam", "Rose", "Malo", "Alice", "Sacha", "Nina", "Tom", "Lou", "Noé", "Mila", "Paul", "Anna", "Léo", "Iris", "Yanis"];

/// Visage dessiné : couleur de peau, cheveux (forme, couleur), yeux, lunettes, barbe, chapeau.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visage {
    pub peau: usize,
    pub coiffure: usize,
    pub cheveux: usize,
    pub yeux: usize,
    pub lunettes: bool,
    pub barbe: bool,
    pub chapeau: bool,
}

impl Visage {
    pub fn hasard() -> Self {
        Visage { peau: h(5), coiffure: h(5), cheveux: h(6), yeux: h(4), lunettes: h(3) == 0, barbe: h(4) == 0, chapeau: h(5) == 0 }
    }
}

pub fn dessiner_visage(p: &egui::Painter, c: Pos2, r: f32, v: &Visage) {
    let peaux = [Color32::from_rgb(255, 224, 196), Color32::from_rgb(241, 194, 150), Color32::from_rgb(198, 134, 66), Color32::from_rgb(141, 85, 36), Color32::from_rgb(90, 55, 30)];
    let cheveux = [Color32::from_rgb(30, 25, 20), Color32::from_rgb(110, 70, 30), Color32::from_rgb(230, 190, 90), Color32::from_rgb(200, 80, 30), Color32::from_rgb(200, 200, 200), Color32::from_rgb(140, 80, 200)];
    let ch = cheveux[v.cheveux];
    // cheveux derrière (longs)
    if v.coiffure == 2 {
        p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, r * 0.3), Vec2::new(r * 2.1, r * 1.9)), r * 0.5, ch);
    }
    p.circle_filled(c, r, peaux[v.peau]);
    match v.coiffure {
        0 => {}
        1 => {
            p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-r, -r * 0.1), c + Vec2::new(-r * 0.7, -r * 0.85), c + Vec2::new(0.0, -r * 1.1), c + Vec2::new(r * 0.7, -r * 0.85), c + Vec2::new(r, -r * 0.1), c + Vec2::new(0.0, -r * 0.55)], ch, Stroke::NONE));
        }
        3 => {
            for k in 0..7 {
                let a = PI + k as f32 * PI / 6.0;
                p.circle_filled(c + Vec2::angled(a) * r * 0.95, r * 0.32, ch);
            }
        }
        _ => {
            p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-r * 1.02, 0.0), c + Vec2::new(-r * 0.8, -r * 0.8), c + Vec2::new(0.0, -r * 1.12), c + Vec2::new(r * 0.8, -r * 0.8), c + Vec2::new(r * 1.02, 0.0), c + Vec2::new(r * 0.5, -r * 0.5), c + Vec2::new(-r * 0.6, -r * 0.4)], ch, Stroke::NONE));
        }
    }
    if v.chapeau {
        p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -r * 0.85), Vec2::new(r * 2.3, r * 0.2)), 2.0, Color32::from_rgb(60, 60, 90));
        p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -r * 1.2), Vec2::new(r * 1.3, r * 0.7)), 4.0, Color32::from_rgb(60, 60, 90));
    }
    let yeux = [Color32::from_rgb(60, 40, 20), Color32::from_rgb(60, 120, 200), Color32::from_rgb(70, 140, 70), Color32::from_rgb(30, 30, 30)];
    for s in [-1.0, 1.0] {
        let o = c + Vec2::new(s * r * 0.36, -r * 0.1);
        p.circle_filled(o, r * 0.16, Color32::WHITE);
        p.circle_filled(o, r * 0.09, yeux[v.yeux]);
        if v.lunettes {
            p.circle_stroke(o, r * 0.25, Stroke::new(r * 0.06, Color32::from_rgb(30, 30, 30)));
        }
    }
    if v.lunettes {
        p.line_segment([c + Vec2::new(-r * 0.11, -r * 0.1), c + Vec2::new(r * 0.11, -r * 0.1)], Stroke::new(r * 0.06, Color32::from_rgb(30, 30, 30)));
    }
    if v.barbe {
        p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-r * 0.85, r * 0.3), c + Vec2::new(r * 0.85, r * 0.3), c + Vec2::new(r * 0.4, r * 0.95), c + Vec2::new(-r * 0.4, r * 0.95)], ch, Stroke::NONE));
    }
    let bouche: Vec<Pos2> = (0..=8).map(|k| {
        let a = PI * 0.2 + PI * 0.6 * k as f32 / 8.0;
        c + Vec2::new(-a.cos() * r * 0.35, a.sin() * r * 0.3 + r * 0.25)
    }).collect();
    p.add(egui::Shape::line(bouche, Stroke::new(r * 0.07, Color32::from_rgb(150, 50, 50))));
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct HistoMemoire {
    /// jour → scores des 4 jeux
    jours: Vec<(i64, [u32; 4])>,
}

#[derive(Clone, PartialEq, Debug)]
enum Phase {
    Accueil,
    Montre { debut: Instant },
    Saisie,
    Fini { reussi: bool },
}

pub struct Memoire {
    jeu: JeuMemoire,
    niveau: u32,
    phase: Phase,
    suite: Vec<usize>,
    saisie: Vec<usize>,
    nombre: String,
    texte: String,
    cases: Vec<usize>,
    visages: Vec<(Visage, &'static str)>,
    question: usize,
    bons: u32,
    h: HistoMemoire,
    jour: i64,
    meilleur: u32,
}

impl Memoire {
    pub fn new() -> Self {
        let jour = crate::minijeux4::jour_local();
        Memoire { jeu: JeuMemoire::Suites, niveau: 3, phase: Phase::Accueil, suite: vec![], saisie: vec![], nombre: String::new(), texte: String::new(), cases: vec![], visages: vec![], question: 0, bons: 0, h: charger("memoire_jour"), jour, meilleur: 0 }
    }

    fn scores_du_jour(&mut self) -> &mut [u32; 4] {
        if self.h.jours.last().is_none_or(|j| j.0 != self.jour) {
            self.h.jours.push((self.jour, [0; 4]));
        }
        &mut self.h.jours.last_mut().unwrap().1
    }

    fn noter(&mut self, score: u32) {
        let k = JeuMemoire::TOUS.iter().position(|j| *j == self.jeu).unwrap();
        let s = self.scores_du_jour();
        s[k] = s[k].max(score);
        enregistrer("memoire_jour", &self.h);
    }

    fn lancer(&mut self) {
        self.saisie.clear();
        self.texte.clear();
        match self.jeu {
            JeuMemoire::Suites => {
                while self.suite.len() < self.niveau as usize {
                    self.suite.push(h(9));
                }
                self.suite.truncate(self.niveau as usize);
            }
            JeuMemoire::Chiffres => {
                self.nombre = (0..self.niveau).map(|k| (if k == 0 { b'1' + h(9) as u8 } else { b'0' + h(10) as u8 }) as char).collect();
            }
            JeuMemoire::Grille => {
                self.cases.clear();
                while self.cases.len() < self.niveau as usize {
                    let c = h(25);
                    if !self.cases.contains(&c) {
                        self.cases.push(c);
                    }
                }
            }
            JeuMemoire::Visages => {
                let mut noms: Vec<&'static str> = PRENOMS.to_vec();
                melanger(&mut noms);
                self.visages = (0..self.niveau as usize).map(|k| (Visage::hasard(), noms[k])).collect();
                self.question = 0;
                self.bons = 0;
            }
        }
        self.phase = Phase::Montre { debut: Instant::now() };
    }

    fn duree_montre(&self) -> Duration {
        match self.jeu {
            JeuMemoire::Suites => Duration::from_millis(700 * self.niveau as u64 + 300),
            JeuMemoire::Chiffres => Duration::from_millis(800 + 450 * self.niveau as u64),
            JeuMemoire::Grille => Duration::from_millis(1500 + 150 * self.niveau as u64),
            JeuMemoire::Visages => Duration::from_millis(2500 * self.niveau as u64),
        }
    }

    fn niveau_depart(&self) -> u32 {
        match self.jeu {
            JeuMemoire::Suites => 3,
            JeuMemoire::Chiffres => 4,
            JeuMemoire::Grille => 3,
            JeuMemoire::Visages => 3,
        }
    }

    fn reussite(&mut self) {
        self.meilleur = self.meilleur.max(self.niveau);
        self.noter(self.niveau);
        self.niveau += 1;
        self.phase = Phase::Fini { reussi: true };
    }

    fn echec(&mut self) {
        self.noter(self.niveau.saturating_sub(1));
        self.phase = Phase::Fini { reussi: false };
    }
}

const COULEURS_MEM: [Color32; 9] = [Color32::from_rgb(230, 70, 70), Color32::from_rgb(70, 130, 230), Color32::from_rgb(70, 180, 90), Color32::from_rgb(240, 200, 50), Color32::from_rgb(160, 90, 220), Color32::from_rgb(255, 140, 40), Color32::from_rgb(60, 200, 200), Color32::from_rgb(255, 95, 162), Color32::from_rgb(140, 140, 140)];

impl Outil for Memoire {
    fn nom(&self) -> &'static str {
        "🧠 Jeux de mémoire du jour"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn resume(&self) -> Option<String> {
        let fait = self.h.jours.last().is_some_and(|j| j.0 == self.jour && j.1.iter().all(|s| *s > 0));
        (!fait).then(|| "Ton entraînement de mémoire du jour n'est pas fini".into())
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let jour = crate::minijeux4::jour_local();
        if jour != self.jour {
            self.jour = jour;
        }
        let du_jour = *self.scores_du_jour();
        ui.horizontal_wrapped(|ui| {
            for (k, j) in JeuMemoire::TOUS.iter().enumerate() {
                let fait = du_jour[k] > 0;
                if ui.selectable_label(self.jeu == *j, RichText::new(format!("{}{}", if fait { "✅ " } else { "" }, j.nom())).size(16.0)).clicked() {
                    self.jeu = *j;
                    self.niveau = self.niveau_depart();
                    self.meilleur = 0;
                    self.phase = Phase::Accueil;
                    self.suite.clear();
                }
            }
        });
        ui.weak(format!("{} Aujourd'hui : {}", self.jeu.regle(), JeuMemoire::TOUS.iter().zip(du_jour).map(|(j, s)| format!("{} {}", j.nom().split(' ').next().unwrap_or(""), s)).collect::<Vec<_>>().join(" · ")));
        // courbe des 14 derniers jours (total des 4 jeux)
        if self.h.jours.len() > 1 {
            let v: Vec<u32> = self.h.jours.iter().rev().take(14).rev().map(|j| j.1.iter().sum()).collect();
            let mx = *v.iter().max().unwrap_or(&1) as f32;
            let (r, p) = ui.allocate_painter(Vec2::new(14.0 * 14.0, 34.0), Sense::hover());
            for (k, x) in v.iter().enumerate() {
                let hh = 30.0 * *x as f32 / mx.max(1.0);
                p.rect_filled(Rect::from_min_size(Pos2::new(r.rect.left() + k as f32 * 14.0, r.rect.bottom() - hh), Vec2::new(10.0, hh)), 2.0, OR);
            }
            ui.weak("Tes 14 derniers jours");
        }
        ui.separator();
        ui.label(RichText::new(format!("Niveau {}", self.niveau)).size(18.0).strong());
        let montre = matches!(self.phase, Phase::Montre { .. });
        if let Phase::Montre { debut } = self.phase {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
            if debut.elapsed() > self.duree_montre() {
                self.phase = Phase::Saisie;
            }
        }
        match self.phase.clone() {
            Phase::Accueil => {
                if ui.button(RichText::new("▶ Commencer").size(20.0)).clicked() {
                    self.lancer();
                }
            }
            Phase::Fini { reussi } => {
                ui.label(RichText::new(if reussi { "✅ Réussi ! On monte d'un niveau." } else { "❌ Raté !" }).size(20.0).color(if reussi { VERT } else { ROSE }));
                if !reussi {
                    ui.label(format!("Ton meilleur niveau aujourd'hui : {}", self.meilleur.max(du_jour[JeuMemoire::TOUS.iter().position(|j| *j == self.jeu).unwrap()])));
                }
                ui.horizontal(|ui| {
                    if ui.button(RichText::new(if reussi { "Niveau suivant ▶" } else { "Réessayer" }).size(18.0)).clicked() {
                        if !reussi {
                            self.niveau = self.niveau_depart();
                            self.suite.clear();
                        }
                        self.lancer();
                    }
                });
            }
            _ => {}
        }
        let actif = montre || self.phase == Phase::Saisie;
        if !actif {
            return;
        }
        match self.jeu {
            JeuMemoire::Suites => {
                let allumee = if let Phase::Montre { debut } = self.phase {
                    let t = debut.elapsed().as_millis() as u64;
                    let k = (t / 700) as usize;
                    (t % 700 < 500).then(|| self.suite.get(k).copied()).flatten()
                } else {
                    None
                };
                let (r, p) = ui.allocate_painter(Vec2::splat(300.0), Sense::click());
                let mut clic = None;
                for k in 0..9 {
                    let cr = Rect::from_min_size(r.rect.min + Vec2::new((k % 3) as f32 * 100.0, (k / 3) as f32 * 100.0), Vec2::splat(100.0)).shrink(6.0);
                    let on = allumee == Some(k) || (self.phase == Phase::Saisie && r.is_pointer_button_down_on() && r.interact_pointer_pos().is_some_and(|m| cr.contains(m)));
                    p.rect_filled(cr, 12.0, if on { COULEURS_MEM[k] } else { COULEURS_MEM[k].gamma_multiply(0.3) });
                    if r.clicked() && r.interact_pointer_pos().is_some_and(|m| cr.contains(m)) {
                        clic = Some(k);
                    }
                }
                if let (Some(k), Phase::Saisie) = (clic, &self.phase) {
                    self.saisie.push(k);
                    let n = self.saisie.len();
                    if self.suite[n - 1] != k {
                        self.echec();
                    } else if n == self.suite.len() {
                        self.reussite();
                    }
                }
            }
            JeuMemoire::Chiffres => {
                if montre {
                    ui.label(RichText::new(&self.nombre).size(60.0).monospace().color(OR));
                } else {
                    let r = ui.add(egui::TextEdit::singleline(&mut self.texte).font(egui::TextStyle::Heading).hint_text("le nombre").desired_width(260.0));
                    r.request_focus();
                    if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button("✔").clicked() {
                        let t: String = self.texte.chars().filter(|c| c.is_ascii_digit()).collect();
                        if t == self.nombre {
                            self.reussite();
                        } else {
                            self.texte = format!("C'était {}", self.nombre);
                            self.echec();
                        }
                    }
                }
            }
            JeuMemoire::Grille => {
                let (r, p) = ui.allocate_painter(Vec2::splat(300.0), Sense::click());
                let mut clic = None;
                for k in 0..25 {
                    let cr = Rect::from_min_size(r.rect.min + Vec2::new((k % 5) as f32 * 60.0, (k / 5) as f32 * 60.0), Vec2::splat(60.0)).shrink(4.0);
                    let on = (montre && self.cases.contains(&k)) || self.saisie.contains(&k);
                    p.rect_filled(cr, 8.0, if on { Color32::from_rgb(80, 160, 255) } else { Color32::from_gray(60) });
                    if r.clicked() && r.interact_pointer_pos().is_some_and(|m| cr.contains(m)) {
                        clic = Some(k);
                    }
                }
                if let (Some(k), Phase::Saisie) = (clic, &self.phase) {
                    if !self.saisie.contains(&k) {
                        self.saisie.push(k);
                        if !self.cases.contains(&k) {
                            self.echec();
                        } else if self.saisie.len() == self.cases.len() {
                            self.reussite();
                        }
                    }
                }
            }
            JeuMemoire::Visages => {
                if montre {
                    ui.horizontal_wrapped(|ui| {
                        for (v, n) in &self.visages {
                            ui.vertical(|ui| {
                                let (r, p) = ui.allocate_painter(Vec2::splat(110.0), Sense::hover());
                                dessiner_visage(&p, r.rect.center(), 40.0, v);
                                ui.label(RichText::new(*n).size(18.0).strong());
                            });
                        }
                    });
                } else if self.question < self.visages.len() {
                    let (v, bon) = self.visages[self.question];
                    ui.label(format!("Qui est-ce ? ({}/{})", self.question + 1, self.visages.len()));
                    let (r, p) = ui.allocate_painter(Vec2::splat(140.0), Sense::hover());
                    dessiner_visage(&p, r.rect.center(), 55.0, &v);
                    let mut noms: Vec<&str> = self.visages.iter().map(|x| x.1).collect();
                    noms.sort();
                    let mut choisi = None;
                    ui.horizontal_wrapped(|ui| {
                        for n in noms {
                            if ui.button(RichText::new(n).size(17.0)).clicked() {
                                choisi = Some(n);
                            }
                        }
                    });
                    if let Some(n) = choisi {
                        if n == bon {
                            self.bons += 1;
                            self.question += 1;
                            if self.question == self.visages.len() {
                                self.reussite();
                            }
                        } else {
                            self.texte = format!("C'était {bon}");
                            self.echec();
                        }
                    }
                }
            }
        }
        if !self.texte.is_empty() && matches!(self.phase, Phase::Fini { reussi: false }) {
            ui.label(&self.texte);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabets() {
        assert_eq!(GREC.len(), 24);
        assert_eq!(RUSSE.len(), 33);
        assert_eq!(HIRAGANA.len(), 46);
        assert_eq!(KATAKANA.len(), 46);
        assert_eq!(ARABE.len(), 28);
        assert_eq!(HEBREU.len(), 22);
        for (_, formes) in ARABE {
            assert_eq!(formes.split(' ').count(), 4);
        }
        assert_eq!(syllabe_coreenne("ㅎ", "ㅏ"), Some('하'));
        assert_eq!(syllabe_coreenne("ㄱ", "ㅏ"), Some('가'));
    }

    #[test]
    fn prenoms() {
        assert_eq!(transcrire("Léa", Ecriture::Grec), "Λεα");
        assert_eq!(transcrire("Sacha", Ecriture::Russe), "Саша");
        assert_eq!(transcrire("Nina", Ecriture::Katakana), "ニナ");
        assert_eq!(transcrire("Hugo", Ecriture::Katakana), "フゴ");
        assert_eq!(transcrire("Tom", Ecriture::Katakana), "トム");
        assert_eq!(transcrire("Thomas", Ecriture::Grec), "Θομας");
    }

    #[test]
    fn signes() {
        for c in 'A'..='Z' {
            let (_, d, _) = lettre_lsf(c);
            assert!(!d.is_empty());
        }
        assert!(lien_elix("au revoir").contains("au%20revoir"));
    }

    #[test]
    fn memoire() {
        let mut m = Memoire::new();
        m.jeu = JeuMemoire::Chiffres;
        m.niveau = 5;
        m.lancer();
        assert_eq!(m.nombre.len(), 5);
        m.jeu = JeuMemoire::Visages;
        m.niveau = 4;
        m.lancer();
        let mut n: Vec<&str> = m.visages.iter().map(|v| v.1).collect();
        n.dedup();
        assert_eq!(n.len(), 4);
    }
}
