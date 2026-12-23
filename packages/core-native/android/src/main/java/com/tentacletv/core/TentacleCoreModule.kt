package com.tentacletv.core

import expo.modules.kotlin.Promise
import expo.modules.kotlin.exception.Exceptions
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

/**
 * La porte du moteur Rust, relayée au JavaScript : démarrer, envoyer une intention et rendre sa
 * réponse, faire suivre les évènements. Aucune règle ici, et rien ne change quand une fonction
 * s'ajoute au moteur. Le jumeau de `TentacleCoreModule.swift`.
 */
class TentacleCoreModule : Module() {
  /**
   * L'écoute de CE module, qui rend aussi le stockage au moteur : un rechargement du JavaScript le
   * recrée, et rend la sienne.
   */
  private val forward = CoreCallback { json -> sendEvent(EVENT, mapOf("json" to json)) }
  private var subscription: AutoCloseable? = null

  override fun definition() = ModuleDefinition {
    Name("TentacleCore")

    Events(EVENT)

    OnStartObserving {
      subscription?.close()
      TentacleCore.host.attach(forward)
      subscription = TentacleCore.addListener(forward)
    }

    OnStopObserving { stopListening() }

    OnDestroy { stopListening() }

    // L'identité que l'app annonce à Jellyfin : le natif la rend au moteur, JavaScript endormi ou non.
    Function("setDevice") { deviceJson: String -> TentacleCore.host.setDevice(deviceJson) }

    AsyncFunction("start") { configJson: String ->
      TentacleCore.start(appContext.reactContext ?: throw Exceptions.ReactContextLost(), configJson)
    }

    AsyncFunction("dispatch") { intentJson: String, promise: Promise ->
      TentacleCore.dispatch(intentJson) { json -> promise.resolve(json) }
    }
  }

  private fun stopListening() {
    TentacleCore.host.detach(forward)
    subscription?.close()
    subscription = null
  }

  private companion object {
    const val EVENT = "TentacleCoreEvent"
  }
}
