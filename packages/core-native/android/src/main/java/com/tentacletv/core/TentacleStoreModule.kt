package com.tentacletv.core

import android.content.Context
import expo.modules.kotlin.Promise
import expo.modules.kotlin.exception.Exceptions
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.util.concurrent.Executors

/**
 * La copie native des clés ([TentacleStore]) et les secrets ([TentacleSecrets]), pour le JavaScript :
 * lire et écrire SANS attendre. Le jumeau de `TentacleStoreModule.swift`. ⚠️ Des jetons passent ici :
 * rien ne se journalise, et un échec ne dit que « failed ».
 */
class TentacleStoreModule : Module() {
  private val context: Context
    get() = appContext.reactContext ?: throw Exceptions.ReactContextLost()
  private val store: TentacleStore
    get() = TentacleStore.shared(context)

  override fun definition() = ModuleDefinition {
    Name("TentacleStore")

    // Le moteur vient d'écrire cette clé : son nom seul, la valeur se relit.
    Events(EVENT)

    OnStartObserving { store.listen { key -> sendEvent(EVENT, mapOf("key" to key)) } }

    OnStopObserving { store.listen(null) }

    Function("snapshot") { store.snapshot() }

    Function("replace") { revision: Int, json: String -> store.replace(revision, json) }

    Function("get") { key: String -> store.get(key) }

    Function("write") { key: String, value: String? -> store.write(key, value) }

    Function("acknowledge") { key: String, value: String? -> store.acknowledge(key, value) }

    Function("clear") { store.clear() }

    Function("setEngineKeys") { keys: List<String> -> store.setEngineKeys(keys) }

    Function("secretPeek") { key: String -> TentacleSecrets.peek(key) }

    AsyncFunction("secretGet") { key: String, promise: Promise ->
      settle(promise) { TentacleSecrets.get(context, key) }
    }

    AsyncFunction("secretSet") { key: String, value: String?, promise: Promise ->
      settle(promise) {
        TentacleSecrets.set(context, key, value)
        null
      }
    }

    // L'installation neuve (`freshInstall.ts`) ; ici le coffre part avec l'app, le geste ne coûte rien.
    AsyncFunction("vaultClear") { promise: Promise ->
      settle(promise) {
        TentacleVault.clear(context)
        null
      }
    }
  }

  private fun settle(promise: Promise, work: () -> String?) {
    worker.execute {
      try {
        promise.resolve(work())
      } catch (_: Exception) {
        // Le message de la plateforme ne remonte pas : il pourrait porter une valeur.
        promise.reject("failed", "failed", null)
      }
    }
  }

  private companion object {
    const val EVENT = "TentacleStoreWritten"

    /** Le Keystore attend le matériel : jamais le fil de l'interface, et un seul à la fois. */
    val worker = Executors.newSingleThreadExecutor()
  }
}
