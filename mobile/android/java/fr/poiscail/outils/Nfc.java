package fr.poiscail.outils;

import android.app.Activity;
import android.nfc.NdefMessage;
import android.nfc.NdefRecord;
import android.nfc.NfcAdapter;
import android.nfc.Tag;
import android.nfc.tech.Ndef;
import android.nfc.tech.NdefFormatable;
import java.nio.charset.StandardCharsets;

/**
 * Badges NFC : lecture et écriture pendant que l'outil « Badges NFC » est ouvert (mode lecteur).
 * Le code Rust appelle demarrer / lire / preparer / resultat / arreter.
 */
public class Nfc {
    private static final StringBuilder lus = new StringBuilder();
    private static volatile NdefMessage aEcrire;
    private static volatile String resultat = "";

    /** "" si tout va bien, sinon la raison. */
    public static String demarrer(final Activity a) {
        final NfcAdapter n = NfcAdapter.getDefaultAdapter(a);
        if (n == null) {
            return "Ce téléphone n'a pas de puce NFC.";
        }
        if (!n.isEnabled()) {
            return "Le NFC est coupé : active-le dans les réglages du téléphone.";
        }
        a.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    n.enableReaderMode(a, new NfcAdapter.ReaderCallback() {
                        @Override
                        public void onTagDiscovered(Tag t) {
                            lu(t);
                        }
                    }, NfcAdapter.FLAG_READER_NFC_A | NfcAdapter.FLAG_READER_NFC_B | NfcAdapter.FLAG_READER_NFC_F | NfcAdapter.FLAG_READER_NFC_V, null);
                } catch (Exception e) {
                    // l'activité n'est pas au premier plan : on réessaiera à la prochaine ouverture
                }
            }
        });
        return "";
    }

    public static void arreter(final Activity a) {
        final NfcAdapter n = NfcAdapter.getDefaultAdapter(a);
        if (n == null) {
            return;
        }
        a.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    n.disableReaderMode(a);
                } catch (Exception e) {
                    // déjà arrêté
                }
            }
        });
    }

    /** Badges lus depuis le dernier appel, un par ligne : identifiant, technologies, contenu (séparés par des tabulations). */
    public static synchronized String lire() {
        String s = lus.toString();
        lus.setLength(0);
        return s;
    }

    /** Prépare l'écriture sur le prochain badge : genre "texte" ou "lien". */
    public static void preparer(String genre, String contenu) {
        NdefRecord r = genre.equals("texte") ? NdefRecord.createTextRecord("fr", contenu) : NdefRecord.createUri(contenu);
        aEcrire = new NdefMessage(new NdefRecord[] {r});
        resultat = "";
    }

    public static void annuler() {
        aEcrire = null;
    }

    /** "" : rien de nouveau ; "ok" ; ou la raison de l'échec. */
    public static String resultat() {
        String r = resultat;
        resultat = "";
        return r;
    }

    private static String texte(NdefRecord r) {
        try {
            if (r.getTnf() == NdefRecord.TNF_WELL_KNOWN && java.util.Arrays.equals(r.getType(), NdefRecord.RTD_TEXT)) {
                byte[] p = r.getPayload();
                int langue = p[0] & 0x3F;
                boolean utf16 = (p[0] & 0x80) != 0;
                return new String(p, 1 + langue, p.length - 1 - langue, utf16 ? StandardCharsets.UTF_16 : StandardCharsets.UTF_8);
            }
            android.net.Uri u = r.toUri();
            if (u != null) {
                return u.toString();
            }
            return new String(r.getPayload(), StandardCharsets.UTF_8);
        } catch (Exception e) {
            return "?";
        }
    }

    private static String ecrire(Tag t, NdefMessage m) {
        try {
            Ndef ndef = Ndef.get(t);
            if (ndef != null) {
                ndef.connect();
                try {
                    if (!ndef.isWritable()) {
                        return "Ce badge est protégé en écriture.";
                    }
                    if (ndef.getMaxSize() < m.getByteArrayLength()) {
                        return "Ce badge est trop petit pour ce contenu.";
                    }
                    ndef.writeNdefMessage(m);
                } finally {
                    ndef.close();
                }
                return "ok";
            }
            NdefFormatable f = NdefFormatable.get(t);
            if (f != null) {
                f.connect();
                try {
                    f.format(m);
                } finally {
                    f.close();
                }
                return "ok";
            }
            return "Ce badge ne peut pas recevoir de données (carte bancaire, carte de transport…).";
        } catch (Exception e) {
            return "Écriture ratée : garde le badge collé au téléphone plus longtemps.";
        }
    }

    private static void lu(Tag t) {
        StringBuilder id = new StringBuilder();
        for (byte b : t.getId()) {
            id.append(String.format("%02X", b));
        }
        StringBuilder techs = new StringBuilder();
        for (String s : t.getTechList()) {
            if (techs.length() > 0) {
                techs.append(", ");
            }
            techs.append(s.substring(s.lastIndexOf('.') + 1));
        }
        NdefMessage m = aEcrire;
        if (m != null) {
            aEcrire = null;
            String r = ecrire(t, m);
            resultat = r;
            if (!r.equals("ok")) {
                m = null;
            }
        }
        if (m == null) {
            Ndef ndef = Ndef.get(t);
            if (ndef != null) {
                m = ndef.getCachedNdefMessage();
            }
        }
        StringBuilder contenu = new StringBuilder();
        if (m != null) {
            for (NdefRecord r : m.getRecords()) {
                if (contenu.length() > 0) {
                    contenu.append(" | ");
                }
                contenu.append(texte(r));
            }
        }
        String c = contenu.toString().replace('\t', ' ').replace('\n', ' ');
        synchronized (Nfc.class) {
            lus.append(id).append('\t').append(techs).append('\t').append(c).append('\n');
        }
    }
}
