package fr.poiscail.outils;

import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothManager;
import android.bluetooth.le.BluetoothLeScanner;
import android.bluetooth.le.ScanCallback;
import android.bluetooth.le.ScanResult;
import android.bluetooth.le.ScanSettings;
import android.content.Context;
import android.os.SystemClock;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Radar Bluetooth : écoute les annonces Bluetooth basse consommation des appareils proches.
 *  L'écoute s'arrête toute seule quand l'outil n'est plus regardé depuis 10 s (batterie). */
public final class Radar {
    private static final Map<String, String> vus = new HashMap<>();
    private static ScanCallback rappel;
    private static BluetoothLeScanner scanner;
    private static long dernierLu;

    /** Démarre l'écoute si besoin. Renvoie "" si tout va bien, sinon le problème en français. */
    public static synchronized String demarrer(Context c) {
        dernierLu = SystemClock.elapsedRealtime();
        if (rappel != null) return "";
        try {
            BluetoothManager m = (BluetoothManager) c.getSystemService(Context.BLUETOOTH_SERVICE);
            BluetoothAdapter a = m == null ? null : m.getAdapter();
            if (a == null) return "Pas de Bluetooth sur ce téléphone.";
            if (!a.isEnabled()) return "Le Bluetooth est coupé : allume-le dans les réglages rapides.";
            BluetoothLeScanner s = a.getBluetoothLeScanner();
            if (s == null) return "Le Bluetooth est coupé.";
            ScanCallback r = new ScanCallback() {
                @Override public void onScanResult(int type, ScanResult res) { noter(res); }
                @Override public void onBatchScanResults(List<ScanResult> l) { for (ScanResult res : l) noter(res); }
            };
            s.startScan(null, new ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build(), r);
            rappel = r;
            scanner = s;
            return "";
        } catch (SecurityException e) {
            return "Autorisation Bluetooth refusée.";
        }
    }

    static synchronized void noter(ScanResult r) {
        if (SystemClock.elapsedRealtime() - dernierLu > 10000) {
            arreter();
            return;
        }
        String nom = r.getScanRecord() != null && r.getScanRecord().getDeviceName() != null ? r.getScanRecord().getDeviceName() : "";
        vus.put(r.getDevice().getAddress(), nom.replace('\t', ' ').replace('\n', ' ') + "\t" + r.getRssi());
    }

    /** Appareils vus depuis la dernière lecture : « adresse⇥nom⇥signal » par ligne. */
    public static synchronized String lire() {
        dernierLu = SystemClock.elapsedRealtime();
        StringBuilder b = new StringBuilder();
        for (Map.Entry<String, String> e : vus.entrySet()) b.append(e.getKey()).append('\t').append(e.getValue()).append('\n');
        vus.clear();
        return b.toString();
    }

    static synchronized void arreter() {
        try {
            if (scanner != null && rappel != null) scanner.stopScan(rappel);
        } catch (Exception ignore) {
        }
        scanner = null;
        rappel = null;
    }
}
