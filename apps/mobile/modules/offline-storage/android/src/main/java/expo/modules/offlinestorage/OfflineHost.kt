package expo.modules.offlinestorage

import android.content.Context
import com.tentacletv.core.TentacleCore
import java.io.File
import java.util.concurrent.Executors
import kotlin.math.min
import kotlin.math.roundToInt
import org.json.JSONObject

/**
 * Le hors ligne d'Android, à l'écoute du MOTEUR sans passer par le JavaScript — que React Native gèle dès
 * l'activité en pause. Le moteur décide et tire lui-même les médias (`core/…/offline/runtime/pilot.rs`) ; ici,
 * ce que lui ne peut pas faire :
 *
 * - tenir le processus en vie tant que quelque chose est en route (`OfflineTransferService`), avec sa
 *   notification et son bouton « Tout mettre en pause » ;
 * - refaire l'index d'un fichier Allégé (`Mp4Finalizer`) ;
 * - lui dire le réseau de l'appareil, et si l'app est devant ou derrière (`DeviceWatch`).
 *
 * Il vit pour le PROCESSUS, comme le moteur : un rechargement du JavaScript n'y change rien.
 */
object OfflineHost {
  /** Les mots de la notification, donnés par l'app dans sa langue ; `{count}` et `{percent}` s'y remplacent. */
  data class Words(
    val channel: String,
    val title: String,
    val one: String,
    val many: String,
    val progress: String,
    val pauseAll: String,
  )

  private const val NOTICE_EVERY_MS = 2_000L

  private var listening: AutoCloseable? = null
  private lateinit var context: Context
  @Volatile private var words: Words? = null

  /** Un seul fil pour les notifications, un autre pour les remux : l'un n'attend jamais l'autre. */
  private val notices = Executors.newSingleThreadExecutor()
  private val remuxes = Executors.newSingleThreadExecutor()

  // Ne se touchent que sur le fil des notifications.
  private val seen = HashMap<Long, Pair<Long, Long>>()
  private var held = false
  private var pending = 0
  private var lastNoticeAt = 0L

  /** Écoute le moteur ; la seconde fois, seuls les mots changent (l'app a changé de langue). */
  @Synchronized
  fun start(context: Context, words: Words) {
    this.words = words
    if (listening != null) return
    this.context = context.applicationContext
    listening = TentacleCore.addListener("offline") { json -> hear(json) }
    DeviceWatch.start(this.context)
    OfflineTransferService.onPauseRequested = { tell(JSONObject().put("type", "pauseAll")) }
  }

  /** Une intention du hors ligne. Un refus n'a personne à qui se dire : le moteur sait où il en est. */
  fun tell(intent: JSONObject) {
    TentacleCore.dispatch(intent.put("domain", "offline").toString()) {}
  }

  /** Sur le fil du moteur : rendre la main vite. */
  private fun hear(json: String) {
    val event = runCatching { JSONObject(json) }.getOrNull() ?: return
    when (event.optString("type")) {
      "finalize" -> remuxes.execute { remux(event.getLong("fileId"), event.getString("path"), event.getString("remuxed")) }
      "held" -> notices.execute { onHeld(event.optBoolean("transferring") || event.optBoolean("awaitingRetry")) }
      "progress" -> notices.execute {
        seen[event.getLong("fileId")] = event.optLong("bytesDone") to event.optLong("expectedSize")
        notice(false)
      }
      "changed" -> TentacleCore.dispatch("""{"domain":"offline","type":"engineStatus"}""") { reply -> notices.execute { onStatus(reply) } }
    }
  }

  /** Le moteur a lu l'index, il jugera ce qui est écrit, et remplacera l'original. */
  private fun remux(fileId: Long, path: String, remuxed: String) {
    val verdict = Mp4Finalizer.remux(File(path.removePrefix("file://")), File(remuxed.removePrefix("file://")))
    tell(JSONObject().put("type", "finalized").put("fileId", fileId).put("verdict", verdict))
  }

  private fun onStatus(reply: String) {
    val status = runCatching { JSONObject(reply).optJSONObject("data") }.getOrNull() ?: return
    val next = status.optInt("pending")
    if (next == pending) return
    pending = next
    notice(true)
  }

  /**
   * Ce qui tient l'app : des transferts en vol, OU une relance programmée. « Suivre les seuls transferts en
   * vol » éteignait le service pendant qu'une extension préparait ses titres, et la relance ne partait jamais.
   */
  private fun onHeld(active: Boolean) {
    if (active == held) return
    held = active
    if (active) return hold()
    seen.clear()
    lastNoticeAt = 0
    OfflineTransferService.stop(context)
  }

  private fun hold() {
    val words = words ?: return
    OfflineTransferService.start(context, words.channel, words.title, body(words), words.pauseAll)
  }

  /** Android refuse un service démarré derrière (le Wi-Fi revenu, l'app fermée) : il part au retour devant. */
  internal fun onFront() = notices.execute { if (held && !OfflineTransferService.running) hold() }

  private fun notice(force: Boolean) {
    val words = words ?: return
    val now = System.currentTimeMillis()
    if (!held || (!force && now - lastNoticeAt < NOTICE_EVERY_MS)) return
    lastNoticeAt = now
    OfflineTransferService.update(context, body(words), percent())
  }

  /** Le pour-cent de l'ensemble, ou -1 tant qu'aucune taille n'est connue. */
  private fun percent(): Int {
    val sized = seen.values.filter { it.second > 0 }
    val total = sized.sumOf { it.second }
    return if (total > 0) (100.0 * sized.sumOf { min(it.first, it.second) } / total).roundToInt() else -1
  }

  private fun body(words: Words): String {
    val count = maxOf(1, pending)
    val text = (if (count == 1) words.one else words.many).replace("{count}", count.toString())
    val percent = percent()
    return if (percent < 0) text else "$text · ${words.progress.replace("{percent}", percent.toString())}"
  }
}
