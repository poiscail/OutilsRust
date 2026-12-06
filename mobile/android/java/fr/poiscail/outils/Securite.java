package fr.poiscail.outils;

import android.app.KeyguardManager;
import android.app.admin.DevicePolicyManager;
import android.content.ComponentName;
import android.content.Context;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import android.os.Build;
import android.os.PowerManager;
import android.provider.Settings;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.util.Collections;
import java.util.List;

/**
 * Contrôles de sécurité de l'Optimiseur (lecture seule) : chaque fonction renvoie du texte simple,
 * une ligne par élément, que le Rust découpe.
 */
public class Securite {
    private static String global(Context c, String cle) {
        try {
            return Settings.Global.getString(c.getContentResolver(), cle);
        } catch (Exception e) {
            return null;
        }
    }

    private static String secure(Context c, String cle) {
        try {
            return Settings.Secure.getString(c.getContentResolver(), cle);
        } catch (Exception e) {
            return null;
        }
    }

    /** Réglages : « cle=valeur » par ligne (valeur vide si illisible). */
    public static String reglages(Context c) {
        StringBuilder s = new StringBuilder();
        KeyguardManager km = (KeyguardManager) c.getSystemService(Context.KEYGUARD_SERVICE);
        s.append("verrou=").append(km != null && km.isDeviceSecure()).append('\n');
        s.append("adb=").append(nn(global(c, Settings.Global.ADB_ENABLED))).append('\n');
        s.append("adb_wifi=").append(nn(global(c, "adb_wifi_enabled"))).append('\n');
        s.append("dev=").append(nn(global(c, Settings.Global.DEVELOPMENT_SETTINGS_ENABLED))).append('\n');
        s.append("animation=").append(nn(global(c, Settings.Global.WINDOW_ANIMATION_SCALE))).append('\n');
        s.append("sources_inconnues=").append(c.getPackageManager().canRequestPackageInstalls()).append('\n');
        int certs = 0;
        try {
            KeyStore ks = KeyStore.getInstance("AndroidCAStore");
            ks.load(null, null);
            for (String a : Collections.list(ks.aliases())) if (a.startsWith("user:")) certs++;
        } catch (Exception e) {
            certs = -1;
        }
        s.append("certificats=").append(certs).append('\n');
        DevicePolicyManager dpm = (DevicePolicyManager) c.getSystemService(Context.DEVICE_POLICY_SERVICE);
        int ch = dpm.getStorageEncryptionStatus();
        s.append("chiffre=").append(ch == DevicePolicyManager.ENCRYPTION_STATUS_ACTIVE || ch == DevicePolicyManager.ENCRYPTION_STATUS_ACTIVE_PER_USER).append('\n');
        // Android 16 : AdvancedProtectionManager (par réflexion, absent avant)
        String avance = "";
        try {
            Object apm = c.getSystemService("advanced_protection");
            if (apm != null) avance = String.valueOf(apm.getClass().getMethod("isAdvancedProtectionEnabled").invoke(apm));
        } catch (Throwable e) {
            avance = "";
        }
        s.append("protection_avancee=").append(avance).append('\n');
        s.append("fabricant=").append(Build.MANUFACTURER).append('\n');
        return s.toString();
    }

    private static String nn(String x) {
        return x == null ? "" : x;
    }

    /** Applis administrateurs de l'appareil (peuvent bloquer ou effacer le téléphone). */
    public static String admins(Context c) {
        DevicePolicyManager dpm = (DevicePolicyManager) c.getSystemService(Context.DEVICE_POLICY_SERVICE);
        StringBuilder s = new StringBuilder();
        List<ComponentName> l = dpm.getActiveAdmins();
        if (l != null) for (ComponentName n : l) s.append(n.getPackageName()).append('\n');
        return s.toString();
    }

    /** Applis qui lisent les notifications et services d'accessibilité (lisent l'écran). */
    public static String lecteurs(Context c) {
        StringBuilder s = new StringBuilder();
        for (String cle : new String[] {"enabled_notification_listeners", "enabled_accessibility_services"}) {
            String v = secure(c, cle);
            if (v == null) continue;
            for (String x : v.split(":")) {
                if (x.isEmpty()) continue;
                s.append(cle.contains("notification") ? "notif\t" : "ecran\t").append(x.split("/")[0]).append('\n');
            }
        }
        return s.toString();
    }

    /** Applis (hors système) : paquet, cachée (sans icône), sans économie de batterie, empreinte SHA-1 du certificat. */
    public static String applis(Context c) {
        PackageManager pm = c.getPackageManager();
        PowerManager pw = (PowerManager) c.getSystemService(Context.POWER_SERVICE);
        StringBuilder s = new StringBuilder();
        int drapeau = Build.VERSION.SDK_INT >= 28 ? PackageManager.GET_SIGNING_CERTIFICATES : PackageManager.GET_SIGNATURES;
        for (PackageInfo p : pm.getInstalledPackages(drapeau)) {
            if ((p.applicationInfo.flags & ApplicationInfo.FLAG_SYSTEM) != 0) continue;
            boolean cachee = pm.getLaunchIntentForPackage(p.packageName) == null;
            boolean batterie = pw.isIgnoringBatteryOptimizations(p.packageName);
            String sha = "";
            try {
                Signature[] sig = Build.VERSION.SDK_INT >= 28 ? p.signingInfo.getApkContentsSigners() : p.signatures;
                if (sig != null && sig.length > 0) {
                    byte[] h = MessageDigest.getInstance("SHA-1").digest(sig[0].toByteArray());
                    StringBuilder x = new StringBuilder();
                    for (byte b : h) x.append(String.format("%02X", b));
                    sha = x.toString();
                }
            } catch (Exception e) {
                sha = "";
            }
            s.append(p.packageName).append('\t').append(cachee).append('\t').append(batterie).append('\t').append(sha).append('\n');
        }
        return s.toString();
    }
}
