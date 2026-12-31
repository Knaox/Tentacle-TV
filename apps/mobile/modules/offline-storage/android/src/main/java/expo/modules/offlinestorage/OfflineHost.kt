package expo.modules.offlinestorage

import android.content.Context
import com.tentacletv.core.TentacleCore
import java.io.File
import java.util.concurrent.Executors
import org.json.JSONObject

/**
 * Le hors ligne d'Android, à l'écoute du MOTEUR sans passer par le JavaScript — que React Native gèle dès
 * l'activité en pause. Le moteur décide et tire lui-même les médias (`core/…/offline/runtime/pilot.rs`) ; ici,
 * ce que lui ne peut pas faire :
 *
 * - tenir le processus en vie tant qu'il le demande (`OfflineTransferService`), et afficher la notification qu'il
 *   écrit (`TransferNotice`), avec son bouton « Tout mettre en pause » ;
 * - refaire l'index d'un fichier Allégé, sans réencoder (`Mp4Finalizer`) ;
 * - lui dire le réseau de l'appareil, et si l'app est devant ou derrière (`DeviceWatch`).
 *
 * Il vit pour le PROCESSUS, comme le moteur : un rechargement du JavaScript n'y change rien.
 */
object OfflineHost {
  private var listening: AutoCloseable? = null
  private lateinit var context: Context

  /** Un seul fil pour les notifications, un autre pour les remux : l'un n'attend jamais l'autre. */
  private val notices = Executors.newSingleThreadExecutor()
  private val remuxes = Executors.newSingleThreadExecutor()

  // Ne se touchent que sur le fil des notifications.
  private var held = false
  /** Android n'a pas voulu du service : la notification se pose seule. */
  private var refused = false

  /** Écoute le moteur. Sans effet la seconde fois. */
  @Synchronized
  fun start(context: Context) {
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
      "held" -> notices.execute { onHeld(event.optBoolean("keepsApp")) }
      "live" -> notices.execute { onLive(event.getLong("drawing"), event.optJSONObject("card"), event.optBoolean("held")) }
    }
  }

  /** Le moteur a lu l'index, il jugera ce qui est écrit, et remplacera l'original. */
  private fun remux(fileId: Long, path: String, remuxed: String) {
    val verdict = Mp4Finalizer.remux(File(path.removePrefix("file://")), File(remuxed.removePrefix("file://")))
    tell(JSONObject().put("type", "finalized").put("fileId", fileId).put("verdict", verdict))
  }

  /** Le moteur redessine le suivi. `keeps` : il tient l'app, un service tourne ou va démarrer, et la porte. */
  private fun onLive(drawing: Long, card: JSONObject?, keeps: Boolean) {
    TransferNotice.card = card?.let { TransferNotice.Card(it) }
    if (OfflineTransferService.running && card != null) TransferNotice.onService(context)
    else if (!keeps || refused) TransferNotice.alone(context)
    if (card == null) return
    val fate = if (TransferNotice.allowed(context)) "shown" else "refused"
    tell(JSONObject().put("type", "liveFate").put("drawing", drawing).put("fate", fate))
  }

  private fun onHeld(active: Boolean) {
    if (active == held) return
    held = active
    if (active) return hold()
    refused = false
    OfflineTransferService.stop(context)
    TransferNotice.clearService(context)
    // Le lot attend (Wi-Fi, réseau) : le suivi en direct le dit, seul.
    TransferNotice.alone(context)
  }

  private fun hold() {
    refused = !OfflineTransferService.start(context)
    if (refused) TransferNotice.alone(context)
  }

  /** Android refuse un service démarré derrière (le Wi-Fi revenu, l'app fermée) : il part au retour devant. */
  internal fun onFront() = notices.execute { if (held && !OfflineTransferService.running) hold() }
}
