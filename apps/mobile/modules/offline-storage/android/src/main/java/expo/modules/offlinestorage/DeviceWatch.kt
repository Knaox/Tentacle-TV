package expo.modules.offlinestorage

import android.app.Activity
import android.app.Application
import android.content.Context
import android.os.Bundle
import org.json.JSONObject

/**
 * Ce que l'appareil est, dit au moteur à chaque changement : son réseau par défaut, l'app devant ou derrière.
 * Le moteur en tire ce que les transferts ont le droit de faire (`transfer_gate`) ; ici, aucune règle.
 */
internal object DeviceWatch : Application.ActivityLifecycleCallbacks {
  @Volatile private var network = DefaultNetworkWatch.Facts(null)
  @Volatile private var behind = false
  private var shown = 0

  fun start(context: Context) {
    network = DefaultNetworkWatch.current(context)
    DefaultNetworkWatch.follow(context) { facts ->
      if (facts != network) {
        network = facts
        tell()
      }
    }
    (context.applicationContext as? Application)?.registerActivityLifecycleCallbacks(this)
    // Démarré par l'app ouverte : son activité est déjà là, et ne repassera pas par `onActivityStarted`.
    shown = 1
    tell()
  }

  private fun tell() {
    val facts = JSONObject().put("system", "android").put("network", network.json()).put("behind", behind)
    OfflineHost.tell(JSONObject().put("type", "deviceFacts").put("facts", facts))
  }

  private fun show(count: Int) {
    shown = maxOf(0, count)
    val now = shown == 0
    if (now == behind) return
    behind = now
    tell()
    if (!now) OfflineHost.onFront()
  }

  override fun onActivityStarted(activity: Activity) = show(shown + 1)

  /** Une rotation arrête et relance l'activité : ce n'est pas passer derrière. */
  override fun onActivityStopped(activity: Activity) {
    if (activity.isChangingConfigurations) shown -= 1 else show(shown - 1)
  }

  override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
  override fun onActivityResumed(activity: Activity) = Unit
  override fun onActivityPaused(activity: Activity) = Unit
  override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
  override fun onActivityDestroyed(activity: Activity) = Unit
}
