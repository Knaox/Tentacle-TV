package com.tentacletv.core

import android.content.Context
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import org.json.JSONObject

/**
 * La PORTE du moteur Rust pour le code natif de l'app — une par processus. Le module Expo
 * ([TentacleCoreModule]) la relaie au JavaScript ; un autre module natif s'en sert sans lui
 * (`implementation project(':tentacle-tv-core-native')`).
 *
 * Elle ne porte aucune règle : des messages JSON dans les deux sens, passés tels quels. Le jumeau
 * d'iOS est `TentacleCore` (`ios/TentacleCore.swift`).
 *
 * Le moteur vit pour le PROCESSUS : il est abonné une seule fois, et ses évènements sont remis à
 * chaque écoute en cours. Un rechargement du JavaScript rend la sienne et en reprend une — rien
 * ne s'empile.
 */
object TentacleCore {
  /** La bibliothèque n'est pas dans ce paquet (ou pas pour cette ABI) : pas de moteur ici. */
  const val LIBRARY_MISSING = 4

  private const val NOT_STARTED = """{"status":"refused","code":"not_started"}"""

  private val listeners = CopyOnWriteArrayList<CoreCallback>()
  private var subscribed = false

  /**
   * Démarre le moteur. 0 : démarré, ou déjà là (la configuration du premier démarrage reste) ;
   * sinon le code de l'échec (`tentacle_core.h`, [LIBRARY_MISSING]). Bloque le temps d'ouvrir la
   * base : jamais sur le fil principal.
   */
  @Synchronized
  fun start(context: Context, configJson: String): Int {
    val application = context.applicationContext
    val code = try {
      TentacleCoreBridge.start(application, completed(application, configJson))
    } catch (_: LinkageError) {
      return LIBRARY_MISSING
    }
    if (code == 0 && !subscribed) {
      subscribed = true
      TentacleCoreBridge.subscribe(::emit)
    }
    return code
  }

  /**
   * Envoie une intention. `reply` reçoit la réponse une fois, sur le fil du moteur — un refus est
   * une réponse comme une autre (moteur pas démarré : `not_started`).
   */
  fun dispatch(intentJson: String, reply: CoreCallback) {
    try {
      TentacleCoreBridge.dispatch(intentJson, reply)
    } catch (_: LinkageError) {
      reply.onMessage(NOT_STARTED)
    }
  }

  /**
   * Écoute les évènements du moteur, sur son fil : `listener` rend la main vite. L'écoute dure
   * jusqu'à `close()`.
   *
   * ⚠️ Les évènements du domaine `host` portent des jetons : ils ne se journalisent jamais.
   */
  fun addListener(listener: CoreCallback): AutoCloseable {
    // Une enveloppe par écoute : la même fonction écoutée deux fois se rend une fois à la fois.
    val entry = CoreCallback { json -> listener.onMessage(json) }
    listeners.add(entry)
    return AutoCloseable { listeners.remove(entry) }
  }

  private fun emit(json: String) {
    for (listener in listeners) {
      // Une écoute qui échoue n'en prive aucune autre ; son message ne se journalise pas (jetons).
      runCatching { listener.onMessage(json) }
    }
  }

  /** La configuration de l'appelant, complétée du chemin de la base s'il n'est pas dit. */
  private fun completed(context: Context, configJson: String): String {
    val config = runCatching { JSONObject(configJson) }.getOrNull() ?: return configJson
    if (!config.has("databasePath")) {
      val directory = File(context.filesDir, "tentacle-core").apply { mkdirs() }
      config.put("databasePath", File(directory, "core.db").absolutePath)
    }
    return config.toString()
  }
}
