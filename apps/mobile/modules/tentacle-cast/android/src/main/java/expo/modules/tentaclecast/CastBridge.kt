// Tentacle TV — AGPL-3.0-or-later (lié aux Google Play services par LICENSE-EXCEPTIONS §2).
package expo.modules.tentaclecast

import android.content.Context
import android.net.Uri
import com.google.android.gms.cast.MediaInfo
import com.google.android.gms.cast.MediaLoadRequestData
import com.google.android.gms.cast.MediaMetadata
import com.google.android.gms.cast.MediaSeekOptions
import com.google.android.gms.cast.MediaStatus
import com.google.android.gms.cast.MediaTrack
import com.google.android.gms.cast.framework.CastContext
import com.google.android.gms.cast.framework.CastSession
import com.google.android.gms.cast.framework.CastState
import com.google.android.gms.cast.framework.CastStateListener
import com.google.android.gms.cast.framework.SessionManagerListener
import com.google.android.gms.cast.framework.media.RemoteMediaClient
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.android.gms.common.images.WebImage
import com.tentacletv.core.TentaclePlayerLink
import org.json.JSONObject

/**
 * Google Cast : l'état des télés, que l'app montre (`emitState`), et le média de celle qui a la main. Ce média est mené par le
 * moteur Tentacle, en natif : ses ordres arrivent par la séance de lecture ([attach]), ce que dit la télé y retourne — que le
 * JavaScript soit gelé ou non. Tout se fait sur le fil principal (exigence du SDK). Aucune décision ici.
 */
class CastBridge(private val emitState: (Map<String, Any?>) -> Unit) {
  private var context: CastContext? = null
  private var link: TentaclePlayerLink? = null
  /** L'ouverture remise à la télé : tout ce qu'elle dit porte ce numéro. */
  private var opened = 0

  private val stateListener = CastStateListener { emitState(stateMap()) }

  private val mediaCallback = object : RemoteMediaClient.Callback() {
    override fun onStatusUpdated() = tellStatus()
  }

  private val progressListener = RemoteMediaClient.ProgressListener { _, _ -> tellStatus() }

  private val sessionListener = object : SessionManagerListener<CastSession> {
    override fun onSessionStarted(session: CastSession, sessionId: String) = watch(session)
    override fun onSessionResumed(session: CastSession, wasSuspended: Boolean) = watch(session)
    override fun onSessionEnded(session: CastSession, error: Int) = emitState(stateMap())
    override fun onSessionStarting(session: CastSession) = emitState(stateMap())
    override fun onSessionStartFailed(session: CastSession, error: Int) = emitState(stateMap())
    override fun onSessionEnding(session: CastSession) {}
    override fun onSessionResuming(session: CastSession, sessionId: String) {}
    override fun onSessionResumeFailed(session: CastSession, error: Int) = emitState(stateMap())
    override fun onSessionSuspended(session: CastSession, reason: Int) = emitState(stateMap())
  }

  /** Sans les Google Play services (téléphone « dégooglisé »), pas de Cast : jamais une erreur. */
  fun start(appContext: Context?): Boolean {
    if (context != null) return true
    val ctx = appContext ?: return false
    if (GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(ctx) != ConnectionResult.SUCCESS) return false
    val cast = try {
      @Suppress("DEPRECATION")
      CastContext.getSharedInstance(ctx)
    } catch (e: Exception) {
      return false
    }
    context = cast
    cast.addCastStateListener(stateListener)
    cast.sessionManager.addSessionManagerListener(sessionListener, CastSession::class.java)
    cast.sessionManager.currentCastSession?.let { watch(it) }
    return true
  }

  fun stop() {
    detach()
    context?.removeCastStateListener(stateListener)
    context?.sessionManager?.removeSessionManagerListener(sessionListener, CastSession::class.java)
    client()?.let { it.unregisterCallback(mediaCallback); it.removeProgressListener(progressListener) }
    context = null
  }

  fun mergedSelector() = context?.mergedSelector

  fun isConnected(): Boolean = context?.sessionManager?.currentCastSession?.isConnected == true

  fun stateMap(): Map<String, Any?> {
    val cast = context ?: return mapOf("state" to "unavailable", "deviceName" to null)
    val state = when (cast.castState) {
      CastState.NO_DEVICES_AVAILABLE -> "noDevices"
      CastState.NOT_CONNECTED -> "notConnected"
      CastState.CONNECTING -> "connecting"
      CastState.CONNECTED -> "connected"
      else -> "unavailable"
    }
    return mapOf("state" to state, "deviceName" to cast.sessionManager.currentCastSession?.castDevice?.friendlyName)
  }

  /** La télé joue cette séance : elle s'y présente, et reçoit le flux en cours. */
  fun attach(session: Int) {
    detach()
    link = TentaclePlayerLink(session, "cast") { order -> obey(order) }
  }

  fun detach() {
    link?.close()
    link = null
    opened = 0
  }

  /** Les ordres du moteur Tentacle (`PlayerNativeOrder`) ; ce qu'une télé ne sait pas faire, elle l'ignore. */
  private fun obey(order: JSONObject) {
    when (order.optString("kind")) {
      "open" -> order.optJSONObject("stream")?.let { open(it) }
      "paused" -> if (order.optBoolean("paused")) client()?.pause() else client()?.play()
      "seek" -> client()?.seek(MediaSeekOptions.Builder().setPosition(millis(order.optDouble("seconds"))).build())
    }
  }

  /** Où en est la télé, dans ses mots (`PlayerNativeNews::Tv`). */
  private fun tellStatus() {
    val client = client() ?: return
    if (opened == 0) return
    val status = client.mediaStatus
    val state = when (status?.playerState) {
      MediaStatus.PLAYER_STATE_PLAYING -> "playing"
      MediaStatus.PLAYER_STATE_PAUSED -> "paused"
      MediaStatus.PLAYER_STATE_BUFFERING -> "buffering"
      MediaStatus.PLAYER_STATE_LOADING -> "loading"
      else -> "idle"
    }
    val idle = when (status?.idleReason) {
      MediaStatus.IDLE_REASON_FINISHED -> "finished"
      MediaStatus.IDLE_REASON_CANCELED -> "cancelled"
      MediaStatus.IDLE_REASON_INTERRUPTED -> "interrupted"
      MediaStatus.IDLE_REASON_ERROR -> "error"
      else -> null
    }
    link?.report(
      "tv",
      mapOf(
        "load" to opened,
        "state" to state,
        "idle" to idle,
        "position" to client.approximateStreamPosition / 1000.0,
        "duration" to client.streamDuration / 1000.0,
        "contentId" to client.mediaInfo?.contentId,
      ),
    )
  }

  private fun open(stream: JSONObject) {
    opened = stream.optInt("load")
    val client = client() ?: run {
      // La télé est partie entre-temps : ce lecteur n'a pas pu naître.
      link?.report("failed", mapOf("load" to opened, "code" to 0))
      return
    }
    val metadata = MediaMetadata(MediaMetadata.MEDIA_TYPE_MOVIE).apply {
      putString(MediaMetadata.KEY_TITLE, stream.optString("title"))
      stream.text("subtitleLine")?.let { putString(MediaMetadata.KEY_SUBTITLE, it) }
      stream.text("posterUrl")?.let { addImage(WebImage(Uri.parse(it))) }
    }
    val track = stream.optJSONObject("subtitleFile")?.let { file ->
      MediaTrack.Builder(TEXT_TRACK_ID, MediaTrack.TYPE_TEXT)
        .setSubtype(MediaTrack.SUBTYPE_SUBTITLES)
        .setContentId(file.optString("url"))
        .setContentType("text/vtt")
        .setLanguage(file.text("language"))
        .setName(file.text("label"))
        .build()
    }
    val duration = millis(stream.optDouble("durationSeconds", 0.0))
    val info = MediaInfo.Builder(stream.optString("url"))
      .setStreamType(MediaInfo.STREAM_TYPE_BUFFERED)
      .setContentType(stream.text("contentType") ?: "video/mp4")
      .setMetadata(metadata)
      .apply { if (duration > 0) setStreamDuration(duration) }
      .apply { if (track != null) setMediaTracks(listOf(track)) }
      .build()
    val load = MediaLoadRequestData.Builder()
      .setMediaInfo(info)
      // Une salle qui attend, un film mis en pause : la télé montre sa première image et ne le lance pas.
      .setAutoplay(!stream.optBoolean("paused"))
      .setCurrentTime(millis(stream.optDouble("startSeconds", 0.0)))
      .apply { if (track != null) setActiveTrackIds(longArrayOf(TEXT_TRACK_ID)) }
      .build()
    client.load(load)
  }

  /** Arrêter la diffusion : le média du récepteur, puis la session (la TV revient à son écran). */
  fun endSession() {
    context?.sessionManager?.endCurrentSession(true)
  }

  private fun client(): RemoteMediaClient? = context?.sessionManager?.currentCastSession?.remoteMediaClient

  private fun watch(session: CastSession) {
    session.remoteMediaClient?.let {
      it.unregisterCallback(mediaCallback)
      it.removeProgressListener(progressListener)
      it.registerCallback(mediaCallback)
      it.addProgressListener(progressListener, PROGRESS_INTERVAL_MS)
    }
    emitState(stateMap())
  }

  private fun millis(seconds: Double): Long = if (seconds.isFinite()) (seconds * 1000).toLong().coerceAtLeast(0) else 0

  /** Un texte, ou `null` s'il manque : `optString` rendrait « null ». */
  private fun JSONObject.text(name: String): String? = if (isNull(name)) null else optString(name)

  companion object {
    private const val TEXT_TRACK_ID = 1L
    private const val PROGRESS_INTERVAL_MS = 1000L
  }
}
