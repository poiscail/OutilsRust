package fr.poiscail.outils;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;

/**
 * Demandes d'autorisation fiables :
 * - la fenêtre d'Android est demandée depuis le fil principal (sinon certains téléphones ne l'affichent pas) ;
 * - on retient ce qui a déjà été demandé, pour savoir quand Android ne repose plus la question
 *   (après deux refus) et envoyer alors directement vers les réglages ;
 * - on vérifie que l'autorisation est bien déclarée dans l'appli (sinon Android refuse en silence).
 */
public class Autorisations {
    static final int DONNEE = 0;
    static final int A_DEMANDER = 1;
    static final int REFUSEE_POUR_DE_BON = 2;
    static final int PAS_DECLAREE = 3;

    static SharedPreferences prefs(Context c) {
        return c.getSharedPreferences("autorisations", Context.MODE_PRIVATE);
    }

    static boolean declaree(Context c, String p) {
        try {
            PackageInfo i = c.getPackageManager().getPackageInfo(c.getPackageName(), PackageManager.GET_PERMISSIONS);
            if (i.requestedPermissions == null) return false;
            for (String x : i.requestedPermissions) if (x.equals(p)) return true;
        } catch (Exception e) {
            return true;
        }
        return false;
    }

    /** État d'une autorisation (voir les constantes). */
    public static int etat(Activity a, String p) {
        if (a.checkSelfPermission(p) == PackageManager.PERMISSION_GRANTED) return DONNEE;
        if (!declaree(a, p)) return PAS_DECLAREE;
        boolean dejaDemandee = prefs(a).getBoolean(p, false);
        // déjà demandée, et Android ne veut plus expliquer : il ne reposera plus la question
        if (dejaDemandee && !a.shouldShowRequestPermissionRationale(p)) return REFUSEE_POUR_DE_BON;
        return A_DEMANDER;
    }

    /** Affiche la fenêtre d'Android, depuis le fil principal. */
    public static void demander(final Activity a, final String[] perms) {
        SharedPreferences.Editor e = prefs(a).edit();
        for (String p : perms) e.putBoolean(p, true);
        e.apply();
        a.runOnUiThread(() -> {
            try {
                a.requestPermissions(perms, 7);
            } catch (Exception ignore) {
                // rien : l'appli affichera l'aide vers les réglages
            }
        });
    }
}
