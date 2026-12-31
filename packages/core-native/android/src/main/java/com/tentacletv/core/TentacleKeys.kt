package com.tentacletv.core

import android.content.Context

/** Les clés de l'app ne sont pas encore lisibles : « absente » ne voudrait rien dire. */
internal class KeysNotReady : IllegalStateException("not_ready")

/**
 * Les clés de l'app telles que le MOTEUR les lit et les écrit ([TentacleHost]), sur mobile : la copie native
 * ([TentacleStore]), et [TentacleSecrets] pour les secrets.
 *
 * Chaque app a SON `TentacleKeys`, au même nom et aux deux mêmes fonctions : la TV range les siennes ailleurs
 * (`apps/tv/android/engine/…/TvKeys.kt`) et ne compile pas celui-ci. Le jumeau de `TentacleKeys.swift`.
 */
internal object TentacleKeys {
  fun read(context: Context, key: String): String? {
    if (key in TentacleSecrets.KEYS) return TentacleSecrets.get(context, key)
    return ready { TentacleStore.shared(context).engineGet(key) }
  }

  /** `null` efface. Une clé que l'app n'a pas ouverte au moteur (`setEngineKeys`) est un échec. */
  fun write(context: Context, key: String, value: String?) {
    val store = TentacleStore.shared(context)
    if (key !in TentacleSecrets.KEYS) return ready { store.engineWrite(key, value) }
    if (!store.isOpen(key)) throw TentacleStore.ClosedKey()
    TentacleSecrets.set(context, key, value)
    store.announce(key)
  }

  private inline fun <T> ready(work: () -> T): T = try {
    work()
  } catch (_: TentacleStore.NotFilled) {
    throw KeysNotReady()
  }
}
