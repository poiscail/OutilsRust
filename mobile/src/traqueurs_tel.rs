//! Traqueurs : ceux cachés dans le code des applis (comme Exodus Privacy) et les adresses que le
//! bouclier anti-traqueurs (Bouclier.java) refuse de trouver.
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// (nom, début des classes Java du traqueur dans le code de l'appli)
pub const SIGNATURES: &[(&str, &str)] = &[
    ("Google AdMob (pubs)", "Lcom/google/android/gms/ads/"),
    ("Google AdMob (pubs)", "Lcom/google/ads/"),
    ("Google Firebase Analytics", "Lcom/google/firebase/analytics/"),
    ("Google Analytics", "Lcom/google/android/gms/analytics/"),
    ("Google Tag Manager", "Lcom/google/android/gms/tagmanager/"),
    ("Google Crashlytics", "Lcom/google/firebase/crashlytics/"),
    ("Google Crashlytics", "Lcom/crashlytics/"),
    ("Facebook Analytics", "Lcom/facebook/appevents/"),
    ("Facebook Ads", "Lcom/facebook/ads/"),
    ("Facebook Login", "Lcom/facebook/login/"),
    ("AppsFlyer", "Lcom/appsflyer/"),
    ("Adjust", "Lcom/adjust/sdk/"),
    ("Branch", "Lio/branch/"),
    ("Kochava", "Lcom/kochava/"),
    ("Singular", "Lcom/singular/sdk/"),
    ("Mixpanel", "Lcom/mixpanel/"),
    ("Amplitude", "Lcom/amplitude/"),
    ("Segment", "Lcom/segment/analytics/"),
    ("Flurry", "Lcom/flurry/"),
    ("OneSignal", "Lcom/onesignal/"),
    ("Braze", "Lcom/braze/"),
    ("Braze", "Lcom/appboy/"),
    ("CleverTap", "Lcom/clevertap/"),
    ("Airship", "Lcom/urbanairship/"),
    ("Batch", "Lcom/batch/android/"),
    ("Unity Ads (pubs)", "Lcom/unity3d/ads/"),
    ("AppLovin (pubs)", "Lcom/applovin/"),
    ("ironSource (pubs)", "Lcom/ironsource/"),
    ("Vungle (pubs)", "Lcom/vungle/"),
    ("Chartboost (pubs)", "Lcom/chartboost/"),
    ("InMobi (pubs)", "Lcom/inmobi/"),
    ("Mintegral (pubs)", "Lcom/mbridge/"),
    ("Pangle, TikTok (pubs)", "Lcom/bytedance/sdk/openadsdk/"),
    ("AdColony (pubs)", "Lcom/adcolony/"),
    ("Tapjoy (pubs)", "Lcom/tapjoy/"),
    ("Fyber (pubs)", "Lcom/fyber/"),
    ("StartApp (pubs)", "Lcom/startapp/"),
    ("MoPub (pubs)", "Lcom/mopub/"),
    ("Smaato (pubs)", "Lcom/smaato/"),
    ("Criteo (pubs)", "Lcom/criteo/"),
    ("Taboola (pubs)", "Lcom/taboola/"),
    ("Outbrain (pubs)", "Lcom/outbrain/"),
    ("Moat", "Lcom/moat/analytics/"),
    ("comScore", "Lcom/comscore/"),
    ("Yandex Metrica", "Lcom/yandex/metrica/"),
    ("Huawei Analytics", "Lcom/huawei/hms/analytics/"),
    ("Microsoft App Center", "Lcom/microsoft/appcenter/analytics/"),
    ("New Relic", "Lcom/newrelic/agent/"),
    ("Sentry", "Lio/sentry/"),
    ("Bugsnag", "Lcom/bugsnag/"),
    ("Instabug", "Lcom/instabug/"),
    ("Matomo", "Lorg/matomo/"),
];

/// Adresses de régies de pub et de traqueurs bloquées par le bouclier (et leurs sous-adresses).
/// Pas de facebook.com, connect.facebook.net ni branch.io : ça casserait des connexions et des liens.
pub const DOMAINES: &[&str] = &[
    "doubleclick.net", "googleadservices.com", "googlesyndication.com", "google-analytics.com", "app-measurement.com",
    "adservice.google.com", "admob.com", "googletagmanager.com", "googletagservices.com", "2mdn.net",
    "an.facebook.com", "pixel.facebook.com", "analytics.tiktok.com", "ads.tiktok.com",
    "appsflyer.com", "appsflyersdk.com", "adjust.com", "adjust.io", "kochava.com", "singular.net",
    "mixpanel.com", "amplitude.com", "api.segment.io", "flurry.com", "clevertap-prod.com",
    "unityads.unity3d.com", "applovin.com", "applvn.com", "ironsrc.com", "supersonicads.com",
    "vungle.com", "chartboost.com", "inmobi.com", "startappservice.com", "mopub.com",
    "adcolony.com", "smaato.net", "mintegral.net", "rayjump.com", "pangle.io", "tapjoy.com",
    "fyber.com", "liftoff.io", "bidmachine.io", "criteo.com", "criteo.net", "taboola.com",
    "outbrain.com", "adnxs.com", "rubiconproject.com", "pubmatic.com", "openx.net",
    "casalemedia.com", "scorecardresearch.com", "quantserve.com", "moatads.com", "adsrvr.org",
    "amazon-adsystem.com", "ads.yahoo.com", "advertising.com", "bat.bing.com", "hotjar.com",
    "hotjar.io", "nr-data.net", "mc.yandex.ru", "appmetrica.yandex.net", "yandexadexchange.net",
    "tracking.miui.com", "data.mistat.xiaomi.com", "samsungads.com", "adform.net",
    "smartadserver.com", "teads.tv", "doubleverify.com", "adsafeprotected.com", "demdex.net",
    "omtrdc.net", "everesttech.net", "krxd.net", "bluekai.com", "exelator.com", "crwdcntrl.net",
    "agkn.com", "rlcdn.com", "tapad.com", "outbrainimg.com", "media.net", "zedo.com",
];

/// Fichiers « classes*.dex » (le code) d'un .apk, décompressés.
fn dex_de(apk: &Path) -> std::io::Result<Vec<Vec<u8>>> {
    let mut f = std::fs::File::open(apk)?;
    let long = f.metadata()?.len();
    // fin du zip : répertoire central
    let fin = long.min(66_000);
    f.seek(SeekFrom::Start(long - fin))?;
    let mut queue = vec![0u8; fin as usize];
    f.read_exact(&mut queue)?;
    let eocd = (0..queue.len().saturating_sub(21)).rev().find(|&i| queue[i..i + 4] == [0x50, 0x4b, 5, 6]).ok_or(std::io::ErrorKind::InvalidData)?;
    let u16_ = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize;
    let u32_ = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as u64;
    let (taille_cd, debut_cd) = (u32_(&queue, eocd + 12), u32_(&queue, eocd + 16));
    f.seek(SeekFrom::Start(debut_cd))?;
    let mut cd = vec![0u8; taille_cd.min(64 << 20) as usize];
    f.read_exact(&mut cd)?;
    let mut v = vec![];
    let mut i = 0;
    while i + 46 <= cd.len() && cd[i..i + 4] == [0x50, 0x4b, 1, 2] {
        let (methode, comp, n, e, c) = (u16_(&cd, i + 10), u32_(&cd, i + 20), u16_(&cd, i + 28), u16_(&cd, i + 30), u16_(&cd, i + 32));
        let local = u32_(&cd, i + 42);
        let nom = String::from_utf8_lossy(&cd[i + 46..(i + 46 + n).min(cd.len())]).to_string();
        i += 46 + n + e + c;
        if !(nom.starts_with("classes") && nom.ends_with(".dex")) || comp > 512 << 20 {
            continue;
        }
        let mut lh = [0u8; 30];
        f.seek(SeekFrom::Start(local))?;
        f.read_exact(&mut lh)?;
        f.seek(SeekFrom::Current((u16_(&lh, 26) + u16_(&lh, 28)) as i64))?;
        let mut d = vec![0u8; comp as usize];
        f.read_exact(&mut d)?;
        match methode {
            0 => v.push(d),
            8 => v.extend(miniz_oxide::inflate::decompress_to_vec(&d).ok()),
            _ => {}
        }
    }
    Ok(v)
}

/// Noms des traqueurs trouvés dans le code de l'appli.
pub fn dans_apk(apk: &Path) -> Vec<&'static str> {
    let motif = SIGNATURES.iter().map(|s| regex::escape(s.1)).collect::<Vec<_>>().join("|");
    let re = regex::bytes::Regex::new(&motif).unwrap();
    let mut v: Vec<&str> = vec![];
    for d in dex_de(apk).unwrap_or_default() {
        for m in re.find_iter(&d) {
            if let Some(s) = SIGNATURES.iter().find(|s| s.1.as_bytes() == m.as_bytes()) {
                if !v.contains(&s.0) {
                    v.push(s.0);
                }
            }
        }
    }
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Petit zip à la main : une entrée compressée « classes.dex » et une autre ignorée.
    fn zip(entrees: &[(&str, &[u8])]) -> Vec<u8> {
        let (mut z, mut cd) = (vec![], vec![]);
        for (nom, donnees) in entrees {
            let c = miniz_oxide::deflate::compress_to_vec(donnees, 6);
            let local = z.len() as u32;
            z.extend([0x50, 0x4b, 3, 4, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            z.extend((c.len() as u32).to_le_bytes());
            z.extend((donnees.len() as u32).to_le_bytes());
            z.extend((nom.len() as u16).to_le_bytes());
            z.extend([0, 0]);
            z.extend(nom.as_bytes());
            z.extend(&c);
            cd.extend([0x50, 0x4b, 1, 2, 20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            cd.extend((c.len() as u32).to_le_bytes());
            cd.extend((donnees.len() as u32).to_le_bytes());
            cd.extend((nom.len() as u16).to_le_bytes());
            cd.extend([0u8; 12]);
            cd.extend(local.to_le_bytes());
            cd.extend(nom.as_bytes());
        }
        let debut = z.len() as u32;
        z.extend(&cd);
        z.extend([0x50, 0x4b, 5, 6, 0, 0, 0, 0]);
        z.extend((entrees.len() as u16).to_le_bytes());
        z.extend((entrees.len() as u16).to_le_bytes());
        z.extend((cd.len() as u32).to_le_bytes());
        z.extend(debut.to_le_bytes());
        z.extend([0, 0]);
        z
    }

    #[test]
    fn trouve_les_traqueurs_dans_le_code() {
        let p = std::env::temp_dir().join(format!("traq_{}.apk", std::process::id()));
        let dex = b"dex\n035 ... Lcom/appsflyer/AppsFlyerLib; Lcom/facebook/appevents/AppEventsLogger; Lcom/appsflyer/x;";
        std::fs::write(&p, zip(&[("res/a.png", b"Lcom/mopub/rien"), ("classes.dex", dex), ("classes2.dex", b"Lio/sentry/Sentry;")])).unwrap();
        assert_eq!(dans_apk(&p), ["AppsFlyer", "Facebook Analytics", "Sentry"]);
        let _ = std::fs::remove_file(&p);
    }
}
