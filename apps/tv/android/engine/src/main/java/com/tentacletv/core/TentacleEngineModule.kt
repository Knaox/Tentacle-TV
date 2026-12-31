package com.tentacletv.core

import com.facebook.react.bridge.Arguments
import com.facebook.react.bridge.Promise
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.bridge.ReactContextBaseJavaModule
import com.facebook.react.bridge.ReactMethod
import com.facebook.react.bridge.ReadableArray
import java.io.File
import java.util.concurrent.Executors

/**
 * La porte du moteur Rust, relayée au JavaScript de l'app TV (ancienne architecture de React Native). Démarrer, envoyer une
 * intention, écouter : des messages JSON passés tels quels, aucune règle. Le jumeau de `TentacleEngine.swift`.
 *
 * ⚠️ Ces messages portent des jetons : rien ne se journalise.
 */
class TentacleEngineModule(private val context: ReactApplicationContext) : ReactContextBaseJavaModule(context) {
  /** Ouvrir la base prend du temps : jamais le fil que se partagent tous les modules de l'app. */
  private val starter = Executors.newSingleThreadExecutor { Thread(it, "tentacle-engine") }

  /** L'écoute de CE module : un rechargement du JavaScript le recrée, et rend la sienne. */
  private var subscription: AutoCloseable? = null

  override fun getName(): String = "TentacleEngine"

  /**
   * L'identité que l'app annonce à Jellyfin (JSON de `DeviceInfo`), et les clés que le moteur peut écrire. Rappelée quand
   * elles changent ; toujours avant le démarrage.
   */
  @ReactMethod
  fun configure(deviceJson: String, engineKeys: ReadableArray) {
    TentacleCore.host.setDevice(deviceJson)
    TentacleKeys.open((0 until engineKeys.size()).mapNotNull(engineKeys::getString))
  }

  /**
   * 0 : démarré, ou déjà là ; sinon le code de l'échec (`tentacle_core.h`, [TentacleCore.LIBRARY_MISSING]).
   *
   * Une base qui ne s'ouvre pas (2) se refait, une fois : sur une TV elle ne garde que ce qui se redemande. Sans cela, un
   * fichier abîmé laisserait l'app sans moteur à chaque lancement.
   */
  @ReactMethod
  fun start(configJson: String, promise: Promise) = starter.execute {
    var code = TentacleCore.start(context, configJson)
    if (code == STORAGE_FAILED) {
      File(context.filesDir, "tentacle-core").deleteRecursively()
      code = TentacleCore.start(context, configJson)
    }
    promise.resolve(code)
  }

  /** Une réponse, toujours : un refus en est une. */
  @ReactMethod
  fun dispatch(intentJson: String, promise: Promise) = TentacleCore.dispatch(intentJson) { json -> promise.resolve(json) }

  /** La valeur d'une clé que le moteur vient d'écrire : le JavaScript la remet dans sa mémoire avant que quiconque la lise. */
  @ReactMethod(isBlockingSynchronousMethod = true)
  fun readKey(key: String): String? = runCatching { TentacleKeys.read(context, key) }.getOrNull()

  /** Le coffre du moteur vidé : l'app oublie ses comptes. */
  @ReactMethod
  fun vaultClear(promise: Promise) = starter.execute {
    // Le message du système ne remonte pas : il pourrait porter une valeur.
    runCatching { TentacleVault.clear(context) }.fold({ promise.resolve(null) }, { promise.reject("failed", "failed") })
  }

  @ReactMethod
  @Suppress("UNUSED_PARAMETER")
  fun addListener(event: String) {
    if (subscription != null) return
    subscription = TentacleCore.addListener { json -> emit(CORE_EVENT, "json", json) }
    TentacleKeys.onEngineWrite = { key -> emit(KEY_EVENT, "key", key) }
  }

  @ReactMethod
  @Suppress("UNUSED_PARAMETER")
  fun removeListeners(count: Double) = Unit

  override fun invalidate() {
    subscription?.close()
    subscription = null
    TentacleKeys.onEngineWrite = null
    starter.shutdown()
    super.invalidate()
  }

  private fun emit(event: String, field: String, value: String) {
    if (!context.hasActiveReactInstance()) return
    context.emitDeviceEvent(event, Arguments.createMap().apply { putString(field, value) })
  }

  private companion object {
    const val CORE_EVENT = "TentacleCoreEvent"
    const val KEY_EVENT = "TentacleKeyWritten"
    const val STORAGE_FAILED = 2
  }
}
