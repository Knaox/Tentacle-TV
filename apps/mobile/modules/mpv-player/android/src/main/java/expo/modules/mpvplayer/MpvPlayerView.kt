// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/android/src/main/java/expo/modules/mpvplayer/MpvPlayerView.kt,
// révision 4faddc5f du 2026-09-12), publié sous Mozilla Public License 2.0. Ce
// fichier reste couvert par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ;
// adaptation Tentacle TV : la vue ne reçoit que sa séance, le moteur Tentacle
// mène mpv ; cycle de vie de la surface selon mpv-android, pause en arrière-plan.
package expo.modules.mpvplayer

import android.content.Context
import android.graphics.Color
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.ViewGroup
import com.tentacletv.core.TentaclePlayerLink
import expo.modules.kotlin.AppContext
import expo.modules.kotlin.viewevent.EventDispatcher
import expo.modules.kotlin.views.ExpoView
import org.json.JSONObject

/**
 * La vue native du lecteur avancé sur Android : une `SurfaceView` (la surface
 * va droit au compositeur), le rendu libmpv, et le lien avec la séance de
 * lecture — ses ordres ([obey]) et ce que mpv en fait. Même contrat que
 * `MpvPlayerView+Link.swift`. L'app n'en apprend que la forme de l'image.
 *
 * La surface commande le VO (mpv ne lit `wid` qu'à sa création) et la lecture :
 * sans surface — l'app en fond —, mpv attend, comme le lecteur système Android ;
 * il reprend avec elle si personne ne l'a mis en pause entre-temps.
 */
class MpvPlayerView(context: Context, appContext: AppContext) :
    ExpoView(context, appContext), MpvRendererDelegate, SurfaceHolder.Callback {

    val onPicture by EventDispatcher()

    private val surfaceView: SurfaceView
    internal val renderer = MpvRenderer(context)
    /** Le vote de cadence de la surface (prop `frameRate`). */
    private val refreshMatcher = DisplayRefreshMatcher()
    private var session = 0
    private var link: TentaclePlayerLink? = null
    /** Un flux reçu sans surface : il s'ouvrira avec la prochaine. */
    private var pending: MpvStream? = null
    private var surfaceReady = false
    /** En pause : le dernier ordre reçu. */
    private var paused = false
    private var subtitleScale = 1.0
    private var subtitlePosition = 100
    /** Lecteur quitté (`release`) : un ordre tardif ne relance rien. */
    private var released = false
    /** Le système coupe le film (une autre app, un appel, un casque retiré) : il se tait tout de suite, le moteur décide ensuite. */
    private val sound = FilmSound(
        context,
        quiet = { setPaused(true) },
        tell = { fact, fields -> link?.report("sound", mapOf("fact" to fields + ("fact" to fact))) },
    )

    init {
        setBackgroundColor(Color.BLACK)
        surfaceView = SurfaceView(context).apply {
            layoutParams = ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
        }
        surfaceView.holder.addCallback(this)
        addView(surfaceView)
        renderer.delegate = this
    }

    /** La séance que ce lecteur joue : il s'y présente, et n'en change plus. */
    fun play(number: Int) {
        if (number <= 0 || session != 0 || released) return
        session = number
        link = TentaclePlayerLink(number, "mpv") { order -> obey(order) }
    }

    // MARK: - SurfaceHolder.Callback

    override fun surfaceCreated(holder: SurfaceHolder) {
        surfaceReady = true
        refreshMatcher.onSurfaceAvailable(holder.surface)
        if (renderer.isRunning) {
            attachSurface()
            // Surface recréée (retour au premier plan) : le VO renaît dessus, et la lecture reprend si elle était voulue.
            renderer.restoreVideoOutput()
        }
        renderer.suspendPlayback(false)
        pending?.let {
            pending = null
            start(it)
        }
        if (!paused && renderer.isRunning) sound.take()
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (width > 0 && height > 0) renderer.updateSurfaceSize(width, height)
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceReady = false
        refreshMatcher.onSurfaceLost()
        renderer.suspendPlayback(true)
        renderer.releaseVideoOutput()
    }

    private fun attachSurface() {
        renderer.attachSurface(surfaceView.holder.surface)
        if (surfaceView.width > 0 && surfaceView.height > 0) renderer.updateSurfaceSize(surfaceView.width, surfaceView.height)
    }

    // MARK: - Les ordres du moteur Tentacle (`PlayerNativeOrder`), exécutés tels quels

    private fun obey(order: JSONObject) {
        if (released) return
        when (order.optString("kind")) {
            "open" -> order.optJSONObject("stream")?.let { open(MpvStream(it)) }
            "paused" -> setPaused(order.optBoolean("paused"))
            "seek" -> renderer.seekTo(order.optDouble("seconds"))
            "audio" -> renderer.setAudioTrack(order.optInt("id"))
            "subtitle" -> renderer.setSubtitleTrack(order.number("id")?.toInt())
            "addSubtitle" -> renderer.addSubtitle(order.optString("url"))
            "rate" -> renderer.setSpeed(order.optDouble("rate", 1.0))
            "tune" -> renderer.tune(order.number("reserveSeconds"), order.number("seekBackoffSeconds"))
            "checkStream" -> tell("checked", renderer.checkStream())
            "awake" -> surfaceView.keepScreenOn = order.optBoolean("on")
        }
    }

    private fun open(stream: MpvStream) {
        paused = stream.paused
        if (surfaceReady) start(stream) else pending = stream
    }

    /** mpv naît avec le premier flux : ses options viennent du moteur Tentacle. */
    private fun start(stream: MpvStream) {
        renderer.loadNumber = stream.load
        if (!renderer.isRunning) {
            if (!renderer.start(stream.options)) return
            attachSurface()
        }
        setSubtitles()
        if (!paused) sound.take()
        renderer.load(stream)
        // Un ordre a pu passer pendant que ce flux attendait sa surface.
        renderer.setPaused(paused)
    }

    private fun setPaused(on: Boolean) {
        paused = on
        if (!on) sound.take()
        renderer.setPaused(on)
    }

    /** La taille et la place des sous-titres. mpv peut ne pas être né : elles sont reposées à son premier flux. */
    fun setSubtitles(scale: Double = subtitleScale, position: Int = subtitlePosition) {
        subtitleScale = scale
        subtitlePosition = position
        renderer.setSubtitleScale(scale)
        renderer.setSubtitlePosition(position)
    }

    /** La cadence du film (0 = ne rien demander à l'écran). */
    fun setContentFrameRate(fps: Double) {
        if (released) return
        refreshMatcher.setContentFrameRate(surfaceView.holder.surface, fps.toFloat())
    }

    /**
     * Quitter le lecteur, AVANT la fermeture de l'écran, ou à la destruction de la vue : plus rien ne remonte, le handle
     * meurt et le focus audio est rendu tout de suite. Même contrat qu'iOS.
     */
    fun release() {
        if (released) return
        released = true
        link?.close()
        link = null
        renderer.delegate = null
        renderer.stop()
        // Sortie du lecteur : la surface ne vote plus (la fenêtre, elle, est rendue par l'app).
        refreshMatcher.reset()
        surfaceReady = false
        pending = null
        surfaceView.keepScreenOn = false
        sound.release()
    }

    // MARK: - Ce que fait mpv, redit au moteur Tentacle dans ses mots (`PlayerNativeNews`)

    /** Un fait d'une ouverture : il porte son numéro. */
    private fun tell(kind: String, fields: Map<String, Any?> = emptyMap()) {
        link?.report(kind, fields + ("load" to renderer.loadNumber))
    }

    private fun shaped(width: Int, height: Int) {
        if (width > 0 && height > 0) onPicture(mapOf("width" to width, "height" to height))
    }

    override fun rendererDidLoad(duration: Double, width: Int, height: Int, tracks: List<Map<String, Any>>) {
        tell("loaded", mapOf("duration" to duration, "width" to width, "tracks" to tracks))
        shaped(width, height)
    }

    override fun rendererDidUpdateTracks(tracks: List<Map<String, Any>>) = tell("tracks", mapOf("tracks" to tracks))

    override fun rendererDidUpdatePicture(width: Int, height: Int) = shaped(width, height)

    override fun rendererDidProgress(position: Double, duration: Double, cacheSeconds: Double, inputBps: Double) =
        tell("progress", mapOf("position" to position, "duration" to duration, "cacheSeconds" to cacheSeconds, "inputBps" to inputBps))

    override fun rendererDidRestart(position: Double) = tell("restart", mapOf("position" to position))

    override fun rendererDidPauseByItself(isPaused: Boolean) {
        paused = isPaused
        link?.report("paused", mapOf("paused" to isPaused))
    }

    override fun rendererDidChangeBuffering(isBuffering: Boolean) = tell("buffering", mapOf("buffering" to isBuffering))

    override fun rendererDidFail(born: Boolean, message: String?) = tell("failed", if (born) mapOf("message" to message) else mapOf("code" to 0))

    override fun rendererDidEnd() = tell("ended")
}
