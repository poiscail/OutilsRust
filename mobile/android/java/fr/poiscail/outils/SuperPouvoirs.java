package fr.poiscail.outils;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.RemoteInput;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.nsd.NsdManager;
import android.net.nsd.NsdServiceInfo;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import java.io.File;
import java.net.InetAddress;
import java.net.NetworkInterface;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Collections;

/**
 * « Super-pouvoirs » de l'Optimiseur : Outils parle au débogage sans fil de son propre téléphone,
 * comme le ferait un ordinateur. Ici : trouver les ports (mDNS), demander le code d'association dans
 * une notification (la fenêtre des Réglages se ferme si on change d'appli), allumer et couper le
 * débogage sans fil (une fois la permission WRITE_SECURE_SETTINGS donnée par adb).
 */
public class SuperPouvoirs {
    static final int NOTIF = 4700;
    static volatile int portAssoc, portConnexion;
    private static NsdManager nsd;

    /** Lance la recherche des ports (une seule fois) et renvoie « pair=…\nconnect=… ». */
    public static String chercher(Context c) {
        synchronized (SuperPouvoirs.class) {
            if (nsd == null) {
                nsd = (NsdManager) c.getApplicationContext().getSystemService(Context.NSD_SERVICE);
                ecouter("_adb-tls-pairing._tcp", true);
                ecouter("_adb-tls-connect._tcp", false);
            }
        }
        return "pair=" + portAssoc + "\nconnect=" + portConnexion + "\n";
    }

    /** Oublie le port de connexion (il change à chaque allumage du débogage). */
    public static String oublier(Context c) {
        portConnexion = 0;
        return "";
    }

    private static boolean local(InetAddress a) {
        try {
            for (NetworkInterface n : Collections.list(NetworkInterface.getNetworkInterfaces()))
                for (InetAddress x : Collections.list(n.getInetAddresses())) if (x.equals(a)) return true;
        } catch (Exception e) {
            // pas de réseau
        }
        return false;
    }

    private static void ecouter(String type, boolean assoc) {
        nsd.discoverServices(type, NsdManager.PROTOCOL_DNS_SD, new NsdManager.DiscoveryListener() {
            public void onStartDiscoveryFailed(String t, int e) {}
            public void onStopDiscoveryFailed(String t, int e) {}
            public void onDiscoveryStarted(String t) {}
            public void onDiscoveryStopped(String t) {}
            public void onServiceLost(NsdServiceInfo i) {}
            public void onServiceFound(NsdServiceInfo i) {
                resoudre(i, assoc, 0);
            }
        });
    }

    @SuppressWarnings("deprecation")
    private static void resoudre(NsdServiceInfo i, boolean assoc, int essai) {
        nsd.resolveService(i, new NsdManager.ResolveListener() {
            public void onResolveFailed(NsdServiceInfo x, int e) {
                // une seule résolution à la fois : on réessaie un peu plus tard
                if (e == NsdManager.FAILURE_ALREADY_ACTIVE && essai < 10)
                    new android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(() -> resoudre(i, assoc, essai + 1), 300);
            }
            public void onServiceResolved(NsdServiceInfo x) {
                // seulement ce téléphone, pas les autres appareils du Wi-Fi
                if (x.getHost() == null || !local(x.getHost())) return;
                if (assoc) portAssoc = x.getPort();
                else portConnexion = x.getPort();
            }
        });
    }

    /** Notification où taper le code d'association (reste visible par-dessus les Réglages). */
    public static String demanderCode(Context c) {
        NotificationManager nm = (NotificationManager) c.getSystemService(Context.NOTIFICATION_SERVICE);
        nm.createNotificationChannel(new NotificationChannel("superpouvoirs", "Super-pouvoirs d'Outils", NotificationManager.IMPORTANCE_HIGH));
        RemoteInput ri = new RemoteInput.Builder("code").setLabel("Code à 6 chiffres").build();
        int f = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
        PendingIntent pi = PendingIntent.getBroadcast(c, 0, new Intent(c, Recu.class), f);
        Notification.Action a = new Notification.Action.Builder(null, "Taper le code", pi).addRemoteInput(ri).build();
        Notification n = new Notification.Builder(c, "superpouvoirs")
                .setSmallIcon(c.getApplicationInfo().icon)
                .setContentTitle("Outils : association")
                .setContentText("Touche « Associer l'appareil avec un code », puis « Taper le code » ici")
                .addAction(a)
                .setOngoing(true)
                .build();
        nm.notify(NOTIF, n);
        return "";
    }

    /** Reçoit le code tapé dans la notification et le pose pour le Rust (adb_code.txt). */
    public static class Recu extends BroadcastReceiver {
        @Override
        public void onReceive(Context c, Intent i) {
            Bundle r = RemoteInput.getResultsFromIntent(i);
            if (r == null || r.getCharSequence("code") == null) return;
            String code = r.getCharSequence("code").toString().replaceAll("[^0-9]", "");
            try {
                Files.write(new File(c.getFilesDir(), "adb_code.txt").toPath(), code.getBytes(StandardCharsets.UTF_8));
            } catch (Exception e) {
                // tant pis
            }
            Notification n = new Notification.Builder(c, "superpouvoirs")
                    .setSmallIcon(c.getApplicationInfo().icon)
                    .setContentTitle("Outils : association en cours…")
                    .build();
            ((NotificationManager) c.getSystemService(Context.NOTIFICATION_SERVICE)).notify(NOTIF, n);
        }
    }

    /** « oui » si Outils peut allumer et couper le débogage sans fil tout seul. */
    public static String peutAllumer(Context c) {
        return c.checkSelfPermission("android.permission.WRITE_SECURE_SETTINGS") == PackageManager.PERMISSION_GRANTED ? "oui" : "non";
    }

    private static String debogage(Context c, int v) {
        try {
            return Settings.Global.putInt(c.getContentResolver(), "adb_wifi_enabled", v) ? "oui" : "non";
        } catch (Exception e) {
            return "non";
        }
    }

    public static String allumer(Context c) {
        return debogage(c, 1);
    }

    public static String eteindre(Context c) {
        return debogage(c, 0);
    }

    /** « oui » si le débogage sans fil est allumé. */
    public static String allume(Context c) {
        return Settings.Global.getInt(c.getContentResolver(), "adb_wifi_enabled", 0) == 1 ? "oui" : "non";
    }
}
