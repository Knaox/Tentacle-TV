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
  /** L'écoute de CE module : un rechargement du JavaScript le recrée, et rend la sienne. */
  private var subscription: AutoCloseable? = null

  override fun definition() = ModuleDefinition {
    Name("TentacleCore")

    Events(EVENT)

    OnStartObserving {
      subscription?.close()
      subscription = TentacleCore.addListener { json -> sendEvent(EVENT, mapOf("json" to json)) }
    }

    OnStopObserving { stopListening() }

    OnDestroy { stopListening() }

    AsyncFunction("start") { configJson: String ->
      TentacleCore.start(appContext.reactContext ?: throw Exceptions.ReactContextLost(), configJson)
    }

    AsyncFunction("dispatch") { intentJson: String, promise: Promise ->
      TentacleCore.dispatch(intentJson) { json -> promise.resolve(json) }
    }
  }

  private fun stopListening() {
    subscription?.close()
    subscription = null
  }

  private companion object {
    const val EVENT = "TentacleCoreEvent"
  }
}
