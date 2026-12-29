package expo.modules.octaveaudio

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.util.Log
import androidx.annotation.OptIn
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.MediaSession
import org.json.JSONObject

/**
 * Le son d'Octave, UN par processus, partagé par le lien du moteur Tentacle ([EngineLink]) et le service de la session
 * média (`OctaveAudioService`) : il survit à un rechargement du JS et à l'application derrière.
 *
 * Il obéit aux ordres du moteur (`obey`), les confie aux platines (`PlaybackCore`), lui rapporte ce qu'elles font
 * (`report`), et tient la session média : le service naît au premier titre et s'arrête à `stop` — ou quand une vidéo
 * part (`handOver`), qui prend alors la notification et le casque. Fil principal seulement.
 *
 * L'application fermée pour de bon (balayée) ARRÊTE la musique (règle du 29/10) : `onTaskRemoved` libère tout et le dit
 * au moteur, qui oublie aussi les écoutes quittées avec leur compte.
 */
@OptIn(UnstableApi::class)
internal object OctaveAudioEngine : PlaybackCore.Host {
    private const val TAG = "OctaveAudio"
    private const val SESSION_ID = "octave-audio"

    private var appContext: Context? = null
    private var showPosition: ((Map<String, Any?>) -> Unit)? = null
    private var positionOwner: Any? = null
    private var core: PlaybackCore? = null
    private var started = false

    /** La session média (une par processus), tant que le service tourne. */
    var session: MediaSession? = null
        private set
    private var service: OctaveAudioService? = null
    private var serviceRequested = false

    /** Une vidéo tient l'écran verrouillé : la musique n'y revient qu'au prochain « Lecture ». */
    private var handedOver = false

    // ── La page ─────────────────────────────────────────────────────────────

    /** Où dessiner la position : un seul module à la fois, le plus récent (rechargement du JS). */
    fun showPositionTo(owner: Any, show: ((Map<String, Any?>) -> Unit)?) {
        if (show == null && positionOwner !== owner) return
        positionOwner = if (show == null) null else owner
        showPosition = show
    }

    /** Le niveau entendu (dBFS), ou rien. */
    fun level(): Double? = core?.frontOrNull?.meter?.level()

    // ── Les ordres du moteur Tentacle (`OctaveEngineCommand`) ────────────────

    fun obey(context: Context, command: JSONObject) {
        appContext = context
        when (command.stringOrNull("command")) {
            "play" -> play(command)
            "setNext" -> setNext(command)
            "pause" -> core?.pause()
            "resume" -> resume()
            "handOver" -> handOver()
            "stop" -> stop()
            "seek" -> core?.seek(command.longOrNull("positionMs") ?: 0, command.stringOrNull("trackKey"))
            "setVolume" -> core?.setVolume(command.doubleOrNull("volume") ?: 1.0, command.doubleOrNull("gain") ?: 1.0)
            "setMuted" -> core?.setMuted(command.optBoolean("muted", false))
            "swapSource" -> swapSource(command)
            "configure" -> EngineLimits.read(command)
            else -> Log.w(TAG, "ordre inconnu")
        }
    }

    private fun core(): PlaybackCore {
        core?.let { return it }
        val context = appContext ?: throw IllegalStateException("octave-audio: contexte Android absent")
        return PlaybackCore(context, this).also { core = it }
    }

    private fun play(command: JSONObject) {
        val entry = entryOf(command) ?: return Log.w(TAG, "titre ou source illisible").let {}
        started = true
        handedOver = false
        core().play(entry, command.longOrNull("startMs") ?: 0)
    }

    private fun setNext(command: JSONObject) {
        val entry = entryOf(command)
        if (entry == null && core == null) return
        core().setNext(entry, command.longOrNull("crossfadeMs") ?: 0)
    }

    /** « Lecture » : la musique reprend aussi l'écran verrouillé à la vidéo qui le tenait. */
    private fun resume() {
        handedOver = false
        core?.resume()
    }

    /**
     * Une vidéo part : la musique se tait et lui laisse la notification, l'écran verrouillé et le casque (un « Lecture »
     * du casque relançait la musique par-dessus le film). Les platines gardent leur titre et leur place.
     */
    private fun handOver() {
        handedOver = true
        core?.let {
            it.pause()
            it.focus.release()
        }
        stopService()
    }

    private fun stop() {
        started = false
        handedOver = false
        stopService()
        core?.let {
            it.release()
            it.queueState()
        }
        core = null
        SourcePolicy.clear()
        // Le moteur le dira aussi ; l'app balayée n'a peut-être plus le temps de l'entendre.
        appContext?.let(OctaveWidget::rest)
    }

    private fun swapSource(command: JSONObject) {
        val trackKey = command.stringOrNull("trackKey") ?: return
        val source = AudioSource.of(command.optJSONObject("source")) ?: return
        SourcePolicy.trust(source)
        if (core?.swap(trackKey, source) == true) report(EngineReports.swapped(trackKey, source.origin))
    }

    /** Un titre (`track`) et sa source : ses en-têtes valent pour l'origine de son adresse. */
    private fun entryOf(command: JSONObject): DeckEntry? {
        val track = command.optJSONObject("track") ?: return null
        val raw = command.optJSONObject("source") ?: return null
        val source = AudioSource.of(raw) ?: return null
        SourcePolicy.trust(source)
        val meta = raw.optJSONObject("meta")?.let {
            TrackMeta(it.stringOrNull("title") ?: "", it.stringOrNull("artist"), it.stringOrNull("album"), it.stringOrNull("artworkUrl"))
        }
        return DeckEntry(track.stringOrNull("key") ?: return null, track.longOrNull("durationMs"), meta, source)
    }

    /** L'application passe derrière ou revient (`StatePace`) : de retour devant, l'état se redit aussitôt. */
    fun setInBackground(background: Boolean) {
        StatePace.inBackground = background
        if (!background) core?.queueState()
    }

    // ── PlaybackCore.Host ───────────────────────────────────────────────────

    override fun report(event: JSONObject) = EngineLink.report(event)

    /** App devant seulement : derrière, rien ne va au JavaScript. */
    override fun showPosition(positionMs: Long, durationMs: Long?, running: Boolean) {
        if (StatePace.inBackground) return
        showPosition?.invoke(mapOf("positionMs" to positionMs.toDouble(), "durationMs" to durationMs?.toDouble(), "running" to running))
    }

    override fun onFrontChanged(player: Player) {
        val current = session ?: return
        if ((current.player as? SessionPlayer)?.wrappedPlayer === player) return
        current.player = SessionPlayer(player, core().remote)
    }

    override fun onPlaybackRequested() {
        // Un « Lecture » venu du système (retour du focus) reprend aussi la notification.
        handedOver = false
        ensureService()
    }

    /** Un geste du widget (`OctaveWidgetActivity`) ; faux : plus aucun titre n'est tenu, l'app doit s'ouvrir. */
    fun fromWidget(gesture: String?): Boolean {
        val held = core?.takeIf { it.frontOrNull?.hasMedia == true } ?: return false
        when (gesture) {
            OctaveWidgetActivity.TOGGLE -> if (held.isPlaying()) held.remote.onSessionPause() else held.remote.onSessionPlay()
            OctaveWidgetActivity.NEXT -> held.remote.onSessionSkip(forward = true)
        }
        return true
    }

    // ── Le service de la session média ──────────────────────────────────────

    fun isPlaying(): Boolean = core?.isPlaying() == true

    /**
     * L'application balayée : la musique s'arrête, la notification part, rien ne sera repris. Le moteur, qui survit avec
     * le processus, l'apprend et vide sa file. Les transferts hors ligne ont leur propre service : ils continuent.
     */
    fun onTaskRemoved() {
        stop()
        report(EngineReports.appClosed())
    }

    /** « Arrêter » de la notification : le son s'arrête et la notification part tout de suite, le moteur vide sa file. */
    private fun stopFromSystem() {
        stop()
        report(EngineReports.remote("stop"))
    }

    private fun ensureService() {
        if (service != null || serviceRequested) return
        val context = appContext ?: return
        try {
            context.startService(Intent(context, OctaveAudioService::class.java))
            serviceRequested = true
        } catch (error: IllegalStateException) {
            // Démarrage refusé en arrière-plan (Android 8+) : nouvel essai à la prochaine lecture.
            Log.w(TAG, "service média non démarré", error)
        }
    }

    fun onServiceCreated(created: OctaveAudioService) {
        serviceRequested = false
        if (handedOver || (!started && !isPlaying())) {
            // La musique s'est arrêtée avant que le service naisse (ou le système le relance seul).
            created.stopSelf()
            return
        }
        service = created
        val core = core()
        val current = session ?: MediaSession.Builder(created, SessionPlayer(core.front.player, core.remote))
            .setId(SESSION_ID)
            .setCallback(StopCommand.callback(::stopFromSystem))
            .setMediaButtonPreferences(listOf(StopCommand.button()))
            .also { builder -> launchIntent(created)?.let { builder.setSessionActivity(it) } }
            .build()
            .also { session = it }
        created.addSession(current)
    }

    fun onServiceDestroyed(destroyed: OctaveAudioService) {
        if (service !== destroyed) return
        releaseSession()
        service = null
    }

    private fun stopService() {
        releaseSession()
        val running = service
        service = null
        serviceRequested = false
        if (running != null) {
            running.stopSelf()
        } else {
            appContext?.let { it.stopService(Intent(it, OctaveAudioService::class.java)) }
        }
    }

    private fun releaseSession() {
        val current = session ?: return
        session = null
        service?.removeSession(current)
        current.release()
    }

    /** Toucher la notification rouvre l'application. */
    private fun launchIntent(context: Context): PendingIntent? {
        val intent = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return null
        return PendingIntent.getActivity(context, 0, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }
}
