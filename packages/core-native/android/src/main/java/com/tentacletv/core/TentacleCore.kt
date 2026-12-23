package com.tentacletv.core

import android.content.Context
import java.io.File
import org.json.JSONObject

/**
 * La PORTE du moteur Rust pour le code natif de l'app — une par processus. Le module Expo
 * ([TentacleCoreModule]) la relaie au JavaScript ; un autre module natif s'en sert sans lui
 * (`implementation project(':tentacle-tv-core-native')`).
 *
 * Elle ne porte aucune règle : des messages JSON dans les deux sens, passés tels quels. Le jumeau
 * d'iOS est `TentacleCore` (`ios/TentacleCore.swift`).
 *
 * Le moteur vit pour le PROCESSUS ; une écoute, non : un rechargement du JavaScript rend la sienne et
 * en reprend une, rien ne s'empile. Ses demandes à la plateforme sont servies ici, en natif
 * ([TentacleHost]) : une écoute ne les voit jamais.
 */
object TentacleCore {
  /** La bibliothèque n'est pas dans ce paquet (ou pas pour cette ABI) : pas de moteur ici. */
  const val LIBRARY_MISSING = 4

  private const val NOT_STARTED = """{"status":"refused","code":"not_started"}"""

  /** Ce qui rend au moteur les services de la plateforme. */
  internal val host = TentacleHost { intentJson -> dispatch(intentJson) {} }
  private var hostServed = false

  /**
   * Démarre le moteur. 0 : démarré, ou déjà là (la configuration du premier démarrage reste) ;
   * sinon le code de l'échec (`tentacle_core.h`, [LIBRARY_MISSING]). Bloque le temps d'ouvrir la
   * base : jamais sur le fil principal.
   */
  @Synchronized
  fun start(context: Context, configJson: String): Int {
    val application = context.applicationContext
    host.context = application
    return try {
      // Avant le démarrage : aucune demande du moteur ne reste sans réponse.
      if (!hostServed) {
        TentacleCoreBridge.serveHost(host::receive)
        hostServed = true
      }
      TentacleCoreBridge.start(application, completed(application, configJson))
    } catch (_: LinkageError) {
      LIBRARY_MISSING
    }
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
   * jusqu'à `close()` : au retour, elle n'est pas en cours d'appel et ne le sera plus ; depuis elle-même,
   * l'appel en cours est le dernier. Ne pas appeler `close()` en tenant un verrou qu'elle attend. Peut
   * précéder [start].
   */
  fun addListener(listener: CoreCallback): AutoCloseable = try {
    // Un écouteur qui échoue n'arrête rien ; son message ne se journalise pas (il peut porter un jeton).
    val id = TentacleCoreBridge.subscribe { json -> runCatching { listener.onMessage(json) } }
    AutoCloseable { TentacleCoreBridge.unsubscribe(id) }
  } catch (_: LinkageError) {
    AutoCloseable {}
  }

  /** Écoute un seul domaine du moteur (`offline`, `octave`, `session`…). */
  fun addListener(domain: String, listener: CoreCallback): AutoCloseable {
    // Le domaine ouvre toujours le message (tenu par un essai du moteur, `tests/door.rs`).
    val opening = "{\"domain\":\"$domain\","
    return addListener { json -> if (json.startsWith(opening)) listener.onMessage(json) }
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
