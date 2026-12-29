// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
package expo.modules.mpvplayer

import android.util.Log

/**
 * Le journal de mpv, à l'échelle du processus : ses avertissements et ses erreurs partent à logcat sous le tag `mpv`,
 * adresses et jetons masqués ([MpvLogRedaction]). Le pont JNI n'y écrit plus rien (le nôtre, voir
 * `android/maven-local/README.md` ; celui d'origine y recopiait tout, l'adresse des films et leur jeton compris).
 * Miroir de `MpvLogger.swift`.
 */
internal object MpvLogger : MPVLib.LogObserver {
    // Niveaux mpv (`mpv_log_level`) : fatal 10, error 20, warn 30, info 40, v 50, debug 60, trace 70.
    const val LEVEL_ERROR = 20
    private const val LEVEL_WARN = 30
    private const val TAG = "mpv"

    override fun logMessage(prefix: String, level: Int, text: String) {
        val line = text.trimEnd()
        if (level > LEVEL_WARN || line.isEmpty()) return
        Log.println(if (level <= LEVEL_ERROR) Log.ERROR else Log.WARN, TAG, "[$prefix] ${MpvLogRedaction.redact(line)}")
    }
}
