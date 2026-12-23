package com.tentacletv.core

import android.content.Context

/** Un message du moteur (réponse ou évènement), en JSON. Appelé sur le fil du moteur. */
fun interface CoreCallback {
  fun onMessage(json: String)
}

/**
 * Les fonctions de la PORTE du moteur Rust, telles que la bibliothèque native les expose
 * (`core/crates/tentacle-core-native/src/android.rs`). Le jumeau de `TentacleCoreBridge.h`.
 *
 * ⚠️ Pas la porte des autres modules : celle-là est [TentacleCore], qui survit à une
 * bibliothèque absente.
 *
 * ⚠️ Le nom de cette classe, son paquet et ceux de ses méthodes sont cherchés par la machine
 * virtuelle (`Java_com_tentacletv_core_TentacleCoreBridge_*`) : ils ne se renomment qu'avec le Rust.
 */
internal object TentacleCoreBridge {
  init {
    System.loadLibrary("tentacle_core")
  }

  /** 0 : démarré (ou déjà là) ; sinon le code de l'échec. */
  @JvmStatic external fun start(context: Context, configJson: String): Int

  /** `callback` reçoit la réponse, une fois — toujours, même en cas de refus. */
  @JvmStatic external fun dispatch(intentJson: String, callback: CoreCallback)

  /** `listener` reçoit chaque évènement, jusqu'à [unsubscribe] du numéro rendu. */
  @JvmStatic external fun subscribe(listener: CoreCallback): Long

  /**
   * `service` reçoit SEUL les demandes du moteur à la plateforme (`host/request`), et répond à
   * chacune par l'intention `host/response`. Un service à la fois : le nouveau remplace l'ancien.
   */
  @JvmStatic external fun serveHost(service: CoreCallback): Long

  /**
   * Au retour, l'écouteur ou le service de ce numéro n'est pas en cours d'appel et ne sera plus
   * appelé ; depuis lui-même, l'appel en cours est le dernier. Ne pas l'appeler en tenant un verrou
   * qu'il attend. Un numéro déjà rendu est sans effet.
   */
  @JvmStatic external fun unsubscribe(listenerId: Long)
}
