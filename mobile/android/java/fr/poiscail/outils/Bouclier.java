package fr.poiscail.outils;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.VpnService;
import android.os.ParcelFileDescriptor;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.InetAddress;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Bouclier anti-traqueurs : un faux VPN qui ne fait passer QUE les questions DNS (« quelle est l'adresse
 * de doubleclick.net ? »). Les traqueurs reçoivent « n'existe pas », le reste est demandé à Quad9.
 * Tout le reste du trafic ne passe pas par lui. Les applis listées dans bouclier_exclues.txt ne sont pas
 * protégées (si une appli ne marche plus).
 */
public class Bouclier extends VpnService implements Runnable {
    static final String DNS_FAUX = "10.111.222.1";
    static final String DNS_VRAI = "9.9.9.9";
    private static volatile Bouclier actuel;
    private ParcelFileDescriptor tun;
    private Thread fil;
    private final Set<String> bloques = new HashSet<>();
    private final Map<String, Integer> compte = new ConcurrentHashMap<>();
    private final ExecutorService pool = Executors.newFixedThreadPool(4);
    private long ecrit;

    /** Allume le bouclier. Faux si Android doit d'abord demander l'accord (la fenêtre s'ouvre). */
    public static boolean demarrer(Activity a) {
        Intent accord = VpnService.prepare(a);
        if (accord != null) {
            a.startActivity(accord);
            return false;
        }
        a.startService(new Intent(a, Bouclier.class));
        return true;
    }

    public static void arreter(Context c) {
        c.startService(new Intent(c, Bouclier.class).setAction("arreter"));
    }

    public static boolean actif() {
        return actuel != null;
    }

    private Set<String> lignes(String nom) {
        Set<String> s = new HashSet<>();
        try {
            for (String l : Files.readAllLines(new File(getFilesDir(), nom).toPath(), StandardCharsets.UTF_8)) {
                if (!l.trim().isEmpty()) s.add(l.trim().toLowerCase());
            }
        } catch (Exception e) {
            // pas encore de fichier
        }
        return s;
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        fermer();
        if (intent != null && "arreter".equals(intent.getAction())) {
            stopSelf();
            return START_NOT_STICKY;
        }
        bloques.clear();
        bloques.addAll(lignes("bouclier_domaines.txt"));
        for (String l : lignes("bouclier_bloques.txt")) {
            String[] x = l.split("\t");
            if (x.length == 2) compte.putIfAbsent(x[0], Integer.parseInt(x[1]));
        }
        Builder b = new Builder().setSession("Outils : bouclier anti-traqueurs").addAddress("10.111.222.2", 32).addDnsServer(DNS_FAUX).addRoute(DNS_FAUX, 32).setBlocking(true);
        for (String p : lignes("bouclier_exclues.txt")) {
            try {
                b.addDisallowedApplication(p);
            } catch (PackageManager.NameNotFoundException e) {
                // appli désinstallée
            }
        }
        tun = b.establish();
        if (tun == null) {
            stopSelf();
            return START_NOT_STICKY;
        }
        actuel = this;
        fil = new Thread(this, "bouclier");
        fil.start();
        return START_STICKY;
    }

    private void fermer() {
        actuel = null;
        if (fil != null) fil.interrupt();
        try {
            if (tun != null) tun.close();
        } catch (Exception e) {
            // déjà fermé
        }
        tun = null;
        fil = null;
    }

    @Override
    public void onRevoke() {
        fermer();
        stopSelf();
    }

    @Override
    public void onDestroy() {
        fermer();
        super.onDestroy();
    }

    @Override
    public void run() {
        ParcelFileDescriptor t = tun;
        try (FileInputStream in = new FileInputStream(t.getFileDescriptor()); FileOutputStream out = new FileOutputStream(t.getFileDescriptor())) {
            byte[] p = new byte[32767];
            while (!Thread.interrupted()) {
                int n = in.read(p);
                if (n < 28 || (p[0] >> 4 & 15) != 4 || p[9] != 17) continue; // IPv4 + UDP seulement
                int ihl = (p[0] & 15) * 4;
                if (n < ihl + 8 + 12 || ((p[ihl + 2] & 255) << 8 | (p[ihl + 3] & 255)) != 53) continue;
                final byte[] paquet = Arrays.copyOf(p, n);
                pool.execute(() -> traiter(paquet, out));
            }
        } catch (Exception e) {
            // tunnel fermé
        }
    }

    /** Fin de la question (après QTYPE et QCLASS) et nom demandé, ou null. */
    static Object[] question(byte[] d) {
        StringBuilder s = new StringBuilder();
        int i = 12;
        while (i < d.length && d[i] != 0) {
            int l = d[i] & 255;
            if (l > 63 || i + 1 + l > d.length) return null;
            if (s.length() > 0) s.append('.');
            s.append(new String(d, i + 1, l, StandardCharsets.US_ASCII));
            i += 1 + l;
        }
        return i + 5 <= d.length ? new Object[] {i + 5, s.toString().toLowerCase()} : null;
    }

    private boolean bloque(String nom) {
        for (String n = nom; ; n = n.substring(n.indexOf('.') + 1)) {
            if (bloques.contains(n)) return true;
            if (n.indexOf('.') < 0) return false;
        }
    }

    private void traiter(byte[] p, FileOutputStream out) {
        int ihl = (p[0] & 15) * 4;
        byte[] dns = Arrays.copyOfRange(p, ihl + 8, p.length);
        Object[] q = question(dns);
        byte[] rep;
        if (q != null && bloque((String) q[1])) {
            // réponse « ce nom n'existe pas » (NXDOMAIN)
            rep = Arrays.copyOf(dns, (int) q[0]);
            rep[2] = (byte) (dns[2] | 0x80);
            rep[3] = (byte) 0x83;
            for (int k = 6; k < 12; k++) rep[k] = 0;
            compte.merge((String) q[1], 1, Integer::sum);
            noter();
        } else {
            try (DatagramSocket s = new DatagramSocket()) {
                protect(s);
                s.setSoTimeout(5000);
                s.send(new DatagramPacket(dns, dns.length, InetAddress.getByName(DNS_VRAI), 53));
                DatagramPacket r = new DatagramPacket(new byte[4096], 4096);
                s.receive(r);
                rep = Arrays.copyOf(r.getData(), r.getLength());
            } catch (Exception e) {
                return;
            }
        }
        // paquet retour : adresses et ports inversés
        byte[] o = new byte[28 + rep.length];
        o[0] = 0x45;
        o[2] = (byte) (o.length >> 8);
        o[3] = (byte) o.length;
        o[8] = 64;
        o[9] = 17;
        System.arraycopy(p, 16, o, 12, 4);
        System.arraycopy(p, 12, o, 16, 4);
        int somme = 0;
        for (int k = 0; k < 20; k += 2) somme += (o[k] & 255) << 8 | (o[k + 1] & 255);
        while (somme >> 16 != 0) somme = (somme & 0xffff) + (somme >> 16);
        o[10] = (byte) (~somme >> 8);
        o[11] = (byte) ~somme;
        o[20] = p[ihl + 2];
        o[21] = p[ihl + 3];
        o[22] = p[ihl];
        o[23] = p[ihl + 1];
        int ul = 8 + rep.length;
        o[24] = (byte) (ul >> 8);
        o[25] = (byte) ul; // somme de contrôle UDP à 0 : permise en IPv4
        System.arraycopy(rep, 0, o, 28, rep.length);
        synchronized (out) {
            try {
                out.write(o);
            } catch (Exception e) {
                // tunnel fermé
            }
        }
    }

    /** Écrit les traqueurs bloqués (domaine, nombre) pour l'écran d'Outils, au plus toutes les 5 s. */
    private synchronized void noter() {
        long t = System.currentTimeMillis();
        if (t - ecrit < 5000) return;
        ecrit = t;
        StringBuilder s = new StringBuilder();
        for (Map.Entry<String, Integer> e : compte.entrySet()) s.append(e.getKey()).append('\t').append(e.getValue()).append('\n');
        try {
            Files.write(new File(getFilesDir(), "bouclier_bloques.txt").toPath(), s.toString().getBytes(StandardCharsets.UTF_8));
        } catch (Exception e) {
            // tant pis
        }
    }
}
