package com.tentacletv.core

import android.content.Context
import expo.modules.kotlin.Promise
import expo.modules.kotlin.exception.Exceptions
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.util.concurrent.Executors

/**
 * Le coffre de la plateforme ([TentacleVault]), relayé au JavaScript tant que c'est lui qui rend
 * au moteur les services de l'hôte. Le jumeau de `TentacleVaultModule.swift`.
 */
class TentacleVaultModule : Module() {
  private val context: Context
    get() = appContext.reactContext ?: throw Exceptions.ReactContextLost()

  override fun definition() = ModuleDefinition {
    Name("TentacleVault")

    AsyncFunction("vaultGet") { key: String, promise: Promise ->
      settle(promise) { TentacleVault.get(context, key) }
    }

    AsyncFunction("vaultSet") { key: String, value: String, promise: Promise ->
      settle(promise) {
        TentacleVault.set(context, key, value)
        null
      }
    }

    AsyncFunction("vaultRemove") { key: String, promise: Promise ->
      settle(promise) {
        TentacleVault.remove(context, key)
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
    /** Un seul fil pour le coffre : deux écritures d'une même clé ne se croisent pas. */
    val worker = Executors.newSingleThreadExecutor()
  }
}
