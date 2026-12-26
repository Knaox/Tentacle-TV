package com.tentacletv.core

import android.content.Context
import java.util.concurrent.Executors
import org.json.JSONArray
import org.json.JSONObject

/**
 * Les SERVICES DE LA PLATEFORME (`host/request`), rendus au moteur en natif : il les obtient même
 * quand Android a gelé le JavaScript. C'est ICI, et nulle part ailleurs, que se décide qui répond à
 * une demande :
 *
 * | Demande | Qui répond |
 * |---|---|
 * | `storageGet`, `storageSet`, `storageRemove` | la copie native des clés ([TentacleStore]) ; un secret, [TentacleSecrets] |
 * | `vaultGet`, `vaultSet`, `vaultRemove` | le coffre du moteur ([TentacleVault]) |
 * | `collate` | ce fichier ([TentacleCollation]) |
 * | `deviceInfo` | ce fichier, d'après ce que l'app a donné avant le démarrage |
 *
 * Le moteur n'ÉCRIT que les clés que l'app lui a ouvertes (`setEngineKeys`) : deux maîtres pour une
 * clé de session, c'est un compte déconnecté sans raison (vécu en 5.0). Une clé fermée est un échec.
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

  fun setDevice(deviceJson: String) {
    device = runCatching { JSONObject(deviceJson) }.getOrNull() ?: return
  }

  /** Une demande du moteur, sur son fil. */
  fun receive(json: String) = worker.execute { serve(json) }

  private fun serve(json: String) {
    val event = runCatching { JSONObject(json) }.getOrNull() ?: return
    val request = event.optJSONObject("request") ?: return
    respond(event.getInt("id"), answer(request))
  }

  private fun answer(request: JSONObject): JSONObject = try {
    val key = request.optString("key")
    val context = checkNotNull(context)
    when (request.optString("kind")) {
      "storageGet" -> {
        val value = if (key in TentacleSecrets.KEYS) TentacleSecrets.get(context, key) else TentacleStore.shared(context).engineGet(key)
        JSONObject().put("kind", "value").put("value", value ?: JSONObject.NULL)
      }
      "storageSet" -> done { write(context, key, request.getString("value")) }
      "storageRemove" -> done { write(context, key, null) }
      "vaultGet" -> JSONObject().put("kind", "value").put("value", TentacleVault.get(context, key) ?: JSONObject.NULL)
      "vaultSet" -> done { TentacleVault.set(context, key, request.getString("value")) }
      "vaultRemove" -> done { TentacleVault.remove(context, key) }
      "deviceInfo" -> device?.let { JSONObject().put("kind", "deviceInfo").put("device", it) } ?: failed("unavailable")
      "collate" -> {
        val keys = request.getJSONArray("keys").let { all -> List(all.length(), all::getString) }
        val ranks = TentacleCollation(request.getJSONObject("collation")).ranks(keys)
        JSONObject().put("kind", "ranks").put("ranks", JSONArray(ranks))
      }
      // Une demande d'un moteur plus récent que cette app.
      else -> failed("unsupported")
    }
  } catch (_: TentacleStore.NotFilled) {
    failed("unavailable")
  } catch (_: Exception) {
    failed("failed")
  }

  private fun write(context: Context, key: String, value: String?) {
    val store = TentacleStore.shared(context)
    if (key !in TentacleSecrets.KEYS) return store.engineWrite(key, value)
    if (!store.isOpen(key)) throw TentacleStore.ClosedKey()
    TentacleSecrets.set(context, key, value)
    store.announce(key)
  }

  private inline fun done(work: () -> Unit): JSONObject {
    work()
    return JSONObject().put("kind", "done")
  }

  private fun respond(id: Int, result: JSONObject) =
    send(JSONObject().put("domain", "host").put("type", "response").put("id", id).put("result", result).toString())

  private fun failed(code: String) = JSONObject().put("kind", "failed").put("code", code)
}
