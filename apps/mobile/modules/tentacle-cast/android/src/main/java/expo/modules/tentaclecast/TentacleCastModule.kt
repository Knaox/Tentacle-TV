// Tentacle TV — AGPL-3.0-or-later (lié aux Google Play services par LICENSE-EXCEPTIONS §2).
package expo.modules.tentaclecast

import androidx.mediarouter.app.MediaRouteChooserDialog
import androidx.mediarouter.app.MediaRouteControllerDialog
import expo.modules.kotlin.functions.Queues
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

/** Le module Expo « TentacleCast » (Android seulement) — contrat JS : `src/TentacleCast.ts`. */
class TentacleCastModule : Module() {
  private val bridge = CastBridge { sendEvent("onCastState", it) }

  override fun definition() = ModuleDefinition {
    Name("TentacleCast")

    Events("onCastState")

    AsyncFunction("start") { -> bridge.start(appContext.reactContext?.applicationContext) }.runOnQueue(Queues.MAIN)
    AsyncFunction("getState") { -> bridge.stateMap() }.runOnQueue(Queues.MAIN)

    // Le choix de la TV (ou, connecté, la fenêtre qui arrête la diffusion) : les
    // fenêtres de MediaRouter, celles que tout utilisateur de Cast connaît.
    AsyncFunction("showPicker") { ->
      val activity = appContext.currentActivity ?: return@AsyncFunction false
      if (bridge.isConnected()) {
        MediaRouteControllerDialog(activity).show()
        return@AsyncFunction true
      }
      val selector = bridge.mergedSelector() ?: return@AsyncFunction false
      MediaRouteChooserDialog(activity).apply { routeSelector = selector }.show()
      true
    }.runOnQueue(Queues.MAIN)

    // La séance de lecture que la télé joue (`openSession` du moteur Tentacle) : le reste ne passe pas par l'app.
    AsyncFunction("attach") { session: Int -> bridge.attach(session) }.runOnQueue(Queues.MAIN)
    AsyncFunction("detach") { -> bridge.detach() }.runOnQueue(Queues.MAIN)
    AsyncFunction("endSession") { -> bridge.endSession() }.runOnQueue(Queues.MAIN)

    OnDestroy { bridge.stop() }
  }
}
