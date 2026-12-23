package com.tentacletv.core

import android.content.Context
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicReference
import org.json.JSONArray
import org.json.JSONObject

/**
 * Les SERVICES DE LA PLATEFORME (`host/request`), rendus au moteur en natif : il les obtient même
 * quand Android a gelé le JavaScript. C'est ICI, et nulle part ailleurs, que se décide qui répond à
 * une demande ; une seule partie répond.
 *
 * | Demande | Qui répond |
 * |---|---|
 * | `collate`, `vaultGet`, `vaultSet`, `vaultRemove` | ce fichier |
 * | `deviceInfo` | ce fichier, une fois l'identité donnée par l'app ; le JavaScript avant |
 * | `storageGet`, `storageSet`, `storageRemove` | le JavaScript ([attach]) |
 *
 * Le stockage n'est pas pris ici : le JavaScript en garde une copie en mémoire, qu'une écriture
 * faite à côté laisserait périmée. JavaScript absent, il est refusé tout de suite ; JavaScript
 * endormi, le moteur renonce au bout de son délai.
 *
 * Le jumeau d'iOS est `TentacleHost.swift`. ⚠️ Ces messages portent des jetons : rien ici ne les
 * journalise, et un échec ne dit que son code.
 */
internal class TentacleHost(private val send: (String) -> Unit) {
  /** Le contexte de l'application, connu au démarrage du moteur. */
  @Volatile var context: Context? = null

  /**
   * Un seul fil : le Keystore peut attendre le matériel, et deux écritures d'une même clé ne se
   * croisent pas. Jamais celui du moteur, qui ne doit pas attendre.
   */
  private val worker = Executors.newSingleThreadExecutor { Thread(it, "tentacle-host") }

  /**
   * L'identité que l'app annonce à Jellyfin (`DeviceInfo`). Elle vient de l'app, pas du paquet : une
   * `versionName` différente ferait voir deux appareils à Jellyfin.
   */
  @Volatile private var device: JSONObject? = null

  /** Ce qui rend le stockage : le JavaScript, le temps qu'il écoute. `null` : il n'est pas là. */
  private val relay = AtomicReference<CoreCallback?>()

  fun setDevice(deviceJson: String) {
    device = runCatching { JSONObject(deviceJson) }.getOrNull() ?: return
  }

  fun attach(storage: CoreCallback) = relay.set(storage)

  /**
   * Sans effet sur un relais venu depuis : au rechargement du JavaScript, l'ancien module peut partir
   * après l'arrivée du nouveau.
   */
  fun detach(storage: CoreCallback) {
    relay.compareAndSet(storage, null)
  }

  /** Une demande du moteur, sur son fil. */
  fun receive(json: String) = worker.execute { serve(json) }

  private fun serve(json: String) {
    val event = runCatching { JSONObject(json) }.getOrNull() ?: return
    val request = event.optJSONObject("request") ?: return
    val id = event.getInt("id")
    val result = answer(request)
    val storage = relay.get()
    when {
      result != null -> respond(id, result)
      storage != null -> storage.onMessage(json)
      else -> respond(id, failed("unavailable"))
    }
  }

  /** `null` : cette demande n'est pas servie ici. */
  private fun answer(request: JSONObject): JSONObject? = try {
    val key = request.optString("key")
    val context = checkNotNull(context)
    when (request.optString("kind")) {
      "vaultGet" -> JSONObject().put("kind", "value").put("value", TentacleVault.get(context, key) ?: JSONObject.NULL)
      "vaultSet" -> done { TentacleVault.set(context, key, request.getString("value")) }
      "vaultRemove" -> done { TentacleVault.remove(context, key) }
      "deviceInfo" -> device?.let { JSONObject().put("kind", "deviceInfo").put("device", it) }
      "collate" -> {
        val keys = request.getJSONArray("keys").let { all -> List(all.length(), all::getString) }
        val ranks = TentacleCollation(request.getJSONObject("collation")).ranks(keys)
        JSONObject().put("kind", "ranks").put("ranks", JSONArray(ranks))
      }
      else -> null
    }
  } catch (_: Exception) {
    failed("failed")
  }

  private inline fun done(work: () -> Unit): JSONObject {
    work()
    return JSONObject().put("kind", "done")
  }

  private fun respond(id: Int, result: JSONObject) =
    send(JSONObject().put("domain", "host").put("type", "response").put("id", id).put("result", result).toString())

  private fun failed(code: String) = JSONObject().put("kind", "failed").put("code", code)
}
