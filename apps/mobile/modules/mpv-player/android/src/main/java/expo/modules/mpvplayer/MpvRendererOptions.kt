// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/android/src/main/java/expo/modules/mpvplayer/MPVLayerRenderer.kt,
// révision 4faddc5f du 2026-09-12), publié sous Mozilla Public License 2.0. Ce
// fichier reste couvert par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ;
// adaptation Tentacle TV : options alignées sur iOS et le bureau.
package expo.modules.mpvplayer

import android.os.Build
import android.system.Os
import android.util.Log
import java.io.File

/** La sortie vidéo, avec son repli : `gpu` si le contexte de gpu-next ne s'ouvre pas. */
internal const val VIDEO_OUTPUT = "gpu-next,gpu"

/**
 * Vrai seulement sur l'émulateur : son MediaCodec (goldfish/ranchu) ne sait
 * pas lier une surface de sortie — le HEVC échoue proprement, le H.264
 * « s'ouvre » et fige le cœur. Décodage logiciel forcé. Seuls des signaux
 * exclusifs à QEMU/SDK sont testés : un vrai appareil ne peut pas correspondre.
 */
internal fun isEmulator(): Boolean {
    val hardware = Build.HARDWARE.lowercase()
    if (hardware == "goldfish" || hardware == "ranchu") return true
    val product = Build.PRODUCT
    if (product == "sdk" || product.startsWith("sdk_")) return true
    val fingerprint = Build.FINGERPRINT
    return fingerprint.startsWith("generic") || fingerprint.contains("emulator", ignoreCase = true)
}

/**
 * Options posées AVANT `init()`. Le rendu passe par gpu-next sur le contexte
 * Android (OpenGL ES) ; le HDR y est tone-mappé (libplacebo sans Vulkan) — ce
 * moteur ne sert qu'à ce qu'ExoPlayer ne lit pas, en SDR dans la pratique.
 * `profile=fast` est le réglage de mpv-android pour un téléphone (écrans
 * denses, GPU modestes) : divergence assumée avec iOS, où le VO ne met rien à
 * l'échelle.
 */
internal fun MpvRenderer.applyInitOptions(handle: MPVLib, common: List<Pair<String, String>>) {
    // Dossier de configuration et fontconfig (nouveau dans libmpv 1.0) dans le
    // stockage interne : l'index des polices persiste entre les lancements au
    // lieu de reparcourir /system/fonts à chaque sous-titre (1 à 2 s, 10 à
    // 30 Mio, mesuré par Streamyfin). Un `mpv.conf` posé là (par `adb shell
    // run-as` sur un build debuggable) surcharge les options ci-dessous.
    val mpvDir = File(context.filesDir, "mpv")
    if (!mpvDir.exists()) mpvDir.mkdirs()
    try {
        Os.setenv("XDG_CACHE_HOME", context.cacheDir.absolutePath, true)
        Os.setenv("XDG_CONFIG_HOME", context.filesDir.absolutePath, true)
        Os.setenv("HOME", context.filesDir.absolutePath, true)
    } catch (e: Exception) {
        Log.w(MpvRenderer.TAG, "environnement fontconfig : ${e.message}")
    }
    handle.setOptionString("config", "yes")
    handle.setOptionString("config-dir", mpvDir.path)

    handle.setOptionString("vo", VIDEO_OUTPUT)
    handle.setOptionString("gpu-context", "android")
    handle.setOptionString("opengl-es", "yes")
    handle.setOptionString("profile", "fast")
    handle.setOptionString("hwdec-codecs", "h264,hevc,mpeg4,mpeg2video,vp8,vp9,av1")
    // `mediacodec-copy` sur téléphone (le plus large) ; logiciel à l'émulateur.
    handle.setOptionString("hwdec", if (isEmulator()) "no" else "mediacodec-copy")
    handle.setOptionString("ao", "audiotrack,opensles")
    // La fenêtre n'existe qu'avec une surface : `force-window` passe à yes à l'attache.
    handle.setOptionString("force-window", "no")
    // TLS : le FFmpeg de libmpv-android parle mbedTLS, qui ne connaît aucun
    // magasin système — sans fichier de certificats, tout https échoue.
    installCaBundle(mpvDir)?.let { handle.setOptionString("tls-ca-file", it.path) }

    // Les réserves, les délais, les reprises : la liste du moteur Tentacle (`core/…/engines/handheld_core.rs`), la même sur
    // iPhone. La police de repli, elle, tient au système (fontconfig).
    for ((name, value) in common + ("sub-font" to "sans-serif")) {
        val status = handle.setOptionString(name, value)
        if (status < 0) Log.w(MpvRenderer.TAG, "option refusée ($status) : $name=$value")
    }
}

/**
 * Le paquet de certificats racine de Mozilla (extrait par curl ; le fichier
 * est `ios/Resources/mpv/cacert.pem` du module, monté en asset par
 * `build.gradle`), copié une fois dans le dossier mpv. Même confiance que le
 * lecteur système : les autorités du système, pas celles de l'utilisateur.
 * Vérifié à l'émulateur face à un serveur Let's Encrypt (chaîne ECDSA P-384).
 */
private fun MpvRenderer.installCaBundle(mpvDir: File): File? {
    val target = File(mpvDir, "cacert.pem")
    try {
        context.assets.open("mpv/cacert.pem").use { input ->
            val bytes = input.readBytes()
            if (!target.exists() || target.length() != bytes.size.toLong()) {
                val temp = File(mpvDir, "cacert.pem.tmp")
                temp.writeBytes(bytes)
                if (!temp.renameTo(target)) target.writeBytes(bytes)
            }
        }
        return target
    } catch (e: Exception) {
        Log.w(MpvRenderer.TAG, "certificats racine indisponibles : ${e.message}")
        return null
    }
}

internal fun MpvRenderer.observeProperties(handle: MPVLib) {
    handle.observeProperty("duration", MPVLib.MPV_FORMAT_DOUBLE)
    handle.observeProperty("time-pos", MPVLib.MPV_FORMAT_DOUBLE)
    handle.observeProperty("pause", MPVLib.MPV_FORMAT_FLAG)
    handle.observeProperty("track-list/count", MPVLib.MPV_FORMAT_INT64)
    handle.observeProperty("paused-for-cache", MPVLib.MPV_FORMAT_FLAG)
    handle.observeProperty("demuxer-cache-duration", MPVLib.MPV_FORMAT_DOUBLE)
    handle.observeProperty("eof-reached", MPVLib.MPV_FORMAT_FLAG)
    handle.observeProperty("video-params/gamma", MPVLib.MPV_FORMAT_STRING)
}
