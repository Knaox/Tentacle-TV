// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/android/src/main/java/expo/modules/mpvplayer/MPVLayerRenderer.kt,
// révision 4faddc5f du 2026-09-12), publié sous Mozilla Public License 2.0. Ce
// fichier reste couvert par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ;
// adaptation Tentacle TV : découpage en extensions, contrat d'événements.
package expo.modules.mpvplayer

import android.content.Context
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Surface
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/**
 * libmpv sur une `Surface` Android (`vo=gpu-next`, `gpu-context=android`).
 * Le handle mpv est par instance. Les extensions (`MpvRendererOptions`,
 * `MpvRendererTracks`, `MpvRendererEvents`) partagent les membres `internal` ;
 * ils sont écrits sur le thread principal et lus sur celui de libmpv, d'où
 * `@Volatile`.
 */
class MpvRenderer(internal val context: Context) : MPVLib.EventObserver {

    companion object {
        internal const val TAG = "MpvRenderer"
        /** Le plus long qu'une surface qui meurt attende un mpv qui s'éteint : il la lâche en une vingtaine de ms. */
        private const val SURFACE_FAREWELL_MS = 400L
    }

    var delegate: MpvRendererDelegate? = null

    internal val mainHandler = Handler(Looper.getMainLooper())
    @Volatile internal var mpv: MPVLib? = null
    @Volatile internal var isRunning = false

    /** Baissé quand un mpv arrêté a lâché la surface (`releaseVideoOutput` l'attend). */
    @Volatile private var farewell: CountDownLatch? = null

    /** Le flux en cours, lu par FILE_LOADED. */
    @Volatile internal var pendingStream: MpvStream? = null
    /** La pause qu'on a demandée à mpv : une autre est de lui. */
    @Volatile internal var wantsPause = false
    /** La dernière erreur que mpv a écrite depuis l'ouverture : libmpv-android ne donne pas la raison d'une fin de fichier. */
    @Volatile internal var lastError: String? = null
    private val errors = object : MPVLib.LogObserver {
        override fun logMessage(prefix: String, level: Int, text: String) {
            if (level <= MpvLogger.LEVEL_ERROR && prefix == "cplayer") lastError = MpvLogRedaction.redact(text.trim())
        }
    }
    /** L'ouverture que mpv joue : un évènement déjà parti quand elle change est celui du fichier d'avant. */
    @Volatile internal var loadNumber = 0
    /** START_FILE reçu pour la demande en cours : un END_FILE d'avant est celui de l'ancien fichier. */
    @Volatile internal var startedCurrentLoad = false
    @Volatile internal var fileLoaded = false
    @Volatile internal var lastBufferingReported = false

    @Volatile internal var cachedPosition = 0.0
    @Volatile internal var cachedDuration = 0.0
    @Volatile internal var cachedCacheSeconds = 0.0
    @Volatile internal var isLoading = false
    @Volatile internal var pausedForCache = false
    @Volatile internal var isSeeking = false
    @Volatile internal var lastProgressUpdateTime = 0L
    /** Sans surface (l'app en fond) : mpv attend, quoi qu'on lui demande. */
    @Volatile private var suspended = false

    /**
     * Crée le handle, pose les options, initialise. Idempotent ; vrai si un handle vit. [options] : celles du moteur
     * Tentacle, communes aux téléphones ; la plateforme pose d'abord les siennes.
     */
    fun start(options: List<Pair<String, String>>): Boolean {
        if (isRunning) return true
        try {
            val handle = MPVLib.create(context)
            mpv = handle
            handle.addObserver(this)
            handle.addLogObserver(MpvLogger)
            handle.addLogObserver(errors)
            applyInitOptions(handle, options)
            handle.initialize()
            observeProperties(handle)
            isRunning = true
            Log.i(TAG, "rendu mpv démarré")
            return true
        } catch (e: Throwable) {
            // `Throwable`, pas `Exception` : une bibliothèque native qui ne se
            // charge pas est une `Error` (`UnsatisfiedLinkError`) — elle
            // planterait la vue au lieu de laisser le moteur Tentacle se
            // replier sur le lecteur système.
            Log.e(TAG, "démarrage du rendu impossible : ${e.message}")
            mpv = null
            notify { it.rendererDidFail(born = false, message = null) }
            return false
        }
    }

    /**
     * Arrête la lecture et détruit le handle. Le `stop` mpv libère le décodeur
     * MediaCodec et `destroy` attend le thread d'événements : travail JNI
     * synchrone qui peut bloquer des centaines de millisecondes — sur un thread
     * d'arrière-plan, jamais sur le principal. Le handle est oublié AVANT : plus
     * personne ne lui parle pendant qu'il meurt.
     */
    fun stop() {
        val handle = mpv ?: return
        mpv = null
        isRunning = false
        fileLoaded = false
        startedCurrentLoad = false
        pendingStream = null
        val letGo = CountDownLatch(1)
        farewell = letGo
        Thread {
            // `vo=null` d'abord : le VO et sa surface EGL sont libérés, synchrone.
            // Puis `force-window=no` avant `stop` : avec keep-open, mpv garderait
            // le VO vivant et tenterait une reconfiguration sur une surface
            // détachée — « Missing surface pointer », fatal (mesuré par Streamyfin).
            try { handle.setPropertyString("vo", "null") } catch (e: Exception) { Log.w(TAG, "vo=null : ${e.message}") }
            letGo.countDown()
            try { handle.setOptionString("force-window", "no") } catch (e: Exception) { Log.w(TAG, "force-window : ${e.message}") }
            try { handle.command(arrayOf("stop")) } catch (e: Exception) { Log.w(TAG, "stop : ${e.message}") }
            try { handle.removeObserver(this) } catch (e: Exception) { Log.w(TAG, "observer : ${e.message}") }
            try { handle.removeLogObserver(errors) } catch (e: Exception) { Log.w(TAG, "error observer : ${e.message}") }
            try { handle.removeLogObserver(MpvLogger) } catch (e: Exception) { Log.w(TAG, "log observer : ${e.message}") }
            try { handle.detachSurface() } catch (e: Exception) { Log.w(TAG, "detachSurface : ${e.message}") }
            // Sans `destroy`, le thread d'événements de libmpv-android resterait
            // bloqué dans mpv_wait_event et sa ref globale épinglerait l'instance :
            // un cœur mpv (décodeur, cache) de plus à chaque lecture. Jamais
            // depuis un rappel mpv (le thread se joindrait lui-même) ; ici, sur
            // un thread à nous, le handle déjà oublié de tous.
            try { handle.destroy() } catch (e: Throwable) { Log.w(TAG, "destroy : ${e.message}") }
        }.also { it.isDaemon = true }.start()
    }

    // MARK: - Surface

    /** La surface arrive (création, retour de PiP) : le VO reste vivant, on la rattache. */
    fun attachSurface(surface: Surface) {
        val handle = mpv ?: return
        if (!isRunning) return
        handle.attachSurface(surface)
        handle.setOptionString("force-window", "yes")
    }

    /**
     * La surface meurt : le VO aussi (`vo=null`, synchrone). mpv ne lit `wid`
     * qu'à la création du VO — un VO gardé vivant rendrait dans une fenêtre
     * libérée (noir, erreurs EGL) — c'est le motif de mpv-android.
     *
     * Film fermé : le handle est déjà oublié et mpv s'éteint sur son fil, alors
     * que la vue part aussitôt. Android veut que plus personne ne dessine quand
     * `surfaceDestroyed` rend la main : on attend que mpv ait lâché la surface.
     */
    fun releaseVideoOutput() {
        val handle = mpv
        if (handle == null) {
            farewell?.await(SURFACE_FAREWELL_MS, TimeUnit.MILLISECONDS)
            farewell = null
            return
        }
        if (!isRunning) return
        handle.setPropertyString("vo", "null")
        handle.setOptionString("force-window", "no")
        handle.detachSurface()
    }

    /** Une surface neuve est attachée : le VO renaît dessus. */
    fun restoreVideoOutput() {
        val handle = mpv ?: return
        if (!isRunning) return
        handle.setPropertyString("vo", VIDEO_OUTPUT)
    }

    /**
     * L'app passe en fond, sa surface meurt : mpv attend, sans l'annoncer — ce qu'on voulait ne change pas, et la lecture
     * reprend avec la surface ([wantsPause]). Parité avec le lecteur système Android.
     */
    fun suspendPlayback(on: Boolean) {
        suspended = on
        applyPause()
    }

    fun updateSurfaceSize(width: Int, height: Int) {
        if (!isRunning) return
        mpv?.setPropertyString("android-surface-size", "${width}x$height")
    }

    // MARK: - Transport

    fun load(stream: MpvStream) {
        val handle = mpv ?: return
        loadNumber = stream.load
        pendingStream = stream
        lastError = null
        wantsPause = stream.paused
        startedCurrentLoad = false
        fileLoaded = false
        isSeeking = false
        updateLoading(true)
        handle.command(arrayOf("stop"))
        // Une ouverture en pause ne montre pas un instant de film. L'inverse attend le fichier (FILE_LOADED) : dit trop tôt,
        // « joue » trouvait mpv encore au bout de l'ancien, et il se remettait en pause.
        if (stream.paused) handle.setPropertyBoolean("pause", true)
        handle.setPropertyDouble("speed", stream.rate)
        handle.setPropertyString("start", if (stream.start > 0) String.format(java.util.Locale.US, "%.3f", stream.start) else "0")
        tune(stream.reserve, stream.seekBackoff)
        // Aucun sous-titre avant la sélection explicite de FILE_LOADED.
        handle.setPropertyString("sid", "no")
        handle.setPropertyString("aid", "auto")
        handle.command(arrayOf("loadfile", loadTarget(stream.url), "replace"))
    }

    /** Un fichier de l'appareil se donne par son chemin décodé : mpv ne dé-percent-encode pas un `file://`. */
    private fun loadTarget(url: String): String {
        if (!url.startsWith("file://", ignoreCase = true)) return url
        return Uri.parse(url).path ?: url
    }

    fun setPaused(paused: Boolean) {
        wantsPause = paused
        applyPause()
    }

    /** La pause que mpv doit tenir maintenant. « Joue » attend que le fichier soit ouvert ([load]). */
    internal fun applyPause() {
        val paused = wantsPause || suspended
        if (paused || fileLoaded) mpv?.setPropertyBoolean("pause", paused)
    }

    /** Une pause observée : de lui-même, ou l'écho d'un ordre ? L'état se relit, un rappel arrive parfois après le suivant. */
    internal fun observedPause() {
        if (!fileLoaded || suspended) return
        val paused = mpv?.getPropertyBoolean("pause") ?: return
        if (paused == wantsPause) return
        wantsPause = paused
        notify(always = true) { it.rendererDidPauseByItself(paused) }
    }

    fun seekTo(seconds: Double) {
        val clamped = maxOf(0.0, seconds)
        cachedPosition = clamped
        mpv?.command(arrayOf("seek", clamped.toString(), "absolute"))
    }

    /** La réserve de départ et le recul des sauts exacts, en cours de lecture ; `null` ne change rien. */
    fun tune(reserveSeconds: Double?, seekBackoffSeconds: Double?) {
        reserveSeconds?.let { mpv?.setPropertyString("cache-pause-wait", it.toString()) }
        seekBackoffSeconds?.let { mpv?.setPropertyString("hr-seek-demuxer-offset", it.toString()) }
    }

    fun setSpeed(speed: Double) { mpv?.setPropertyDouble("speed", speed) }
    fun setSubtitleScale(scale: Double) { mpv?.setPropertyDouble("sub-scale", scale) }
    fun setSubtitlePosition(position: Int) { mpv?.setPropertyInt("sub-pos", position) }

    /** Nommé ainsi et non `setLoading` : le setter de `isLoading` porte déjà cette signature JVM. */
    internal fun updateLoading(loading: Boolean) {
        isLoading = loading
        reportBuffering()
    }

    internal fun reportBuffering() {
        val buffering = isLoading || pausedForCache
        if (buffering == lastBufferingReported) return
        lastBufferingReported = buffering
        notify { it.rendererDidChangeBuffering(buffering) }
    }

    /**
     * Remonte à la vue. Un fait d'une ouverture dépassée s'écarte ; [always] : un fait du lecteur lui-même (sa
     * pause), quel que soit le fichier.
     */
    internal fun notify(always: Boolean = false, block: (MpvRendererDelegate) -> Unit) {
        val told = loadNumber
        mainHandler.post { if (always || told == loadNumber) delegate?.let(block) }
    }

    // MARK: - MPVLib.EventObserver (le détail vit dans MpvRendererEvents)

    override fun eventProperty(property: String) {}
    override fun eventProperty(property: String, value: Long) = MpvRendererEvents.onLong(this, property, value)
    override fun eventProperty(property: String, value: Boolean) = MpvRendererEvents.onBoolean(this, property, value)
    override fun eventProperty(property: String, value: String) = MpvRendererEvents.onString(this, property, value)
    override fun eventProperty(property: String, value: Double) = MpvRendererEvents.onDouble(this, property, value)
    override fun event(eventId: Int) = MpvRendererEvents.onEvent(this, eventId)
}
