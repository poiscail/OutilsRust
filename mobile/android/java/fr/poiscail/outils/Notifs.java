package fr.poiscail.outils;

import android.app.Notification;
import android.os.Bundle;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Filtre anti-pub des notifications : compte les notifications de chaque appli (notifs_compte.txt) et,
 * si notifs_filtre.txt contient « oui », retire celles qui sont des promos (catégorie « promo » ou un mot
 * de notifs_mots.txt dans le texte), en les notant dans notifs_bloquees.txt.
 */
public class Notifs extends NotificationListenerService {
    private final Map<String, Integer> compte = new ConcurrentHashMap<>();
    private final List<String> bloquees = new ArrayList<>();
    private long ecrit;

    private List<String> lignes(String nom) {
        try {
            return Files.readAllLines(new File(getFilesDir(), nom).toPath(), StandardCharsets.UTF_8);
        } catch (Exception e) {
            return new ArrayList<>();
        }
    }

    @Override
    public void onListenerConnected() {
        for (String l : lignes("notifs_compte.txt")) {
            String[] x = l.split("\t");
            if (x.length == 2) compte.putIfAbsent(x[0], Integer.parseInt(x[1]));
        }
        bloquees.addAll(lignes("notifs_bloquees.txt"));
    }

    /** Vrai si la notification ressemble à de la pub. */
    static boolean pub(String categorie, String texte, List<String> mots) {
        if (Notification.CATEGORY_PROMO.equals(categorie)) return true;
        String t = texte.toLowerCase();
        for (String m : mots) if (!m.trim().isEmpty() && t.contains(m.trim().toLowerCase())) return true;
        return false;
    }

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        if (sbn.isOngoing() || sbn.getPackageName().equals(getPackageName())) return;
        Notification n = sbn.getNotification();
        if ((n.flags & Notification.FLAG_GROUP_SUMMARY) != 0) return;
        compte.merge(sbn.getPackageName(), 1, Integer::sum);
        List<String> filtre = lignes("notifs_filtre.txt");
        if (!filtre.isEmpty() && filtre.get(0).trim().equals("oui")) {
            Bundle e = n.extras;
            String texte = e.getCharSequence(Notification.EXTRA_TITLE, "") + " " + e.getCharSequence(Notification.EXTRA_TEXT, "");
            // jamais les messages ni les appels : « profitez bien » d'un proche n'est pas une pub
            boolean message = Notification.CATEGORY_MESSAGE.equals(n.category) || Notification.CATEGORY_CALL.equals(n.category) || Notification.CATEGORY_EMAIL.equals(n.category) || e.containsKey(Notification.EXTRA_MESSAGES);
            if (!message && pub(n.category, texte, lignes("notifs_mots.txt"))) {
                cancelNotification(sbn.getKey());
                synchronized (bloquees) {
                    bloquees.add(0, sbn.getPackageName() + "\t" + texte.replace('\n', ' ').replace('\t', ' '));
                    while (bloquees.size() > 50) bloquees.remove(bloquees.size() - 1);
                }
                ecrit = 0;
            }
        }
        noter();
    }

    private synchronized void noter() {
        long t = System.currentTimeMillis();
        if (t - ecrit < 5000) return;
        ecrit = t;
        StringBuilder s = new StringBuilder();
        for (Map.Entry<String, Integer> e : compte.entrySet()) s.append(e.getKey()).append('\t').append(e.getValue()).append('\n');
        try {
            Files.write(new File(getFilesDir(), "notifs_compte.txt").toPath(), s.toString().getBytes(StandardCharsets.UTF_8));
            synchronized (bloquees) {
                Files.write(new File(getFilesDir(), "notifs_bloquees.txt").toPath(), String.join("\n", bloquees).getBytes(StandardCharsets.UTF_8));
            }
        } catch (Exception e) {
            // tant pis
        }
    }
}
