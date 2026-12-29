package com.tentacletv.core

import android.os.Handler
import android.os.Looper
import org.json.JSONObject

/**
 * LE LIEN d'un lecteur vidéo tenu en natif avec SA séance de lecture (`core/…/playback/session/native.rs`) : ses ordres
 * arrivent ici, ce qu'il dit repart d'ici — que le JavaScript soit gelé ou non. L'app ne donne que le numéro de la séance.
 *
 * Il se présente en naissant (`attach`) : le moteur lui remet le flux en cours, puis les ordres qui l'attendaient. Il ne
 * décide rien et ne traduit rien. Le jumeau d'iOS : `TentaclePlayerLink.swift`.
 *
 * [engine] : `mpv`, `cast`. [onOrder] arrive sur le fil principal, dans l'ordre du moteur.
 */
class TentaclePlayerLink(private val session: Int, private val engine: String, private val onOrder: (JSONObject) -> Unit) {
  private val main = Handler(Looper.getMainLooper())

  /** Lu et changé sur le fil principal : un ordre déjà en route vers un lien fermé s'arrête là. */
  private var closed = false

  /**
   * Le début d'un ordre pour CETTE séance (tenu par un essai du moteur, `session/tests/native.rs`) : les autres messages, qui
   * portent un titre entier, ne se décodent pas pour rien.
   */
  private val opening = "{\"domain\":\"playback\",\"type\":\"player\",\"session\":$session,"

  private val subscription = TentacleCore.addListener { json ->
    if (!json.startsWith(opening)) return@addListener
    val order = JSONObject(json).optJSONObject("order") ?: return@addListener
    main.post { if (!closed) onOrder(order) }
  }

  init {
    report("attach", mapOf("engine" to engine))
  }

  /** Une nouvelle du lecteur. Un nombre qui n'en est pas un (une durée que mpv ne connaît pas) vaut zéro. */
  fun report(kind: String, fields: Map<String, Any?> = emptyMap()) {
    val news = JSONObject().put("kind", kind)
    for ((name, value) in fields) news.put(name, JSONObject.wrap(if (value is Double && !value.isFinite()) 0.0 else value))
    val intent = JSONObject().put("domain", "playback").put("type", "playerNews").put("session", session).put("news", news)
    TentacleCore.dispatch(intent.toString()) {}
  }

  /** Le lecteur s'en va. Fil principal. */
  fun close() {
    if (closed) return
    closed = true
    report("detach", mapOf("engine" to engine))
    subscription.close()
  }
}
