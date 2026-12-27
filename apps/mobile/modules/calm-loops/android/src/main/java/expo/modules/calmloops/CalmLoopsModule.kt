package expo.modules.calmloops

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.PowerManager
import androidx.core.content.ContextCompat
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import expo.modules.kotlin.types.Enumerable

enum class BarsMotion(val value: String) : Enumerable {
  DANCE("dance"),
  REST("rest"),
  STILL("still"),
}

class CalmLoopsModule : Module() {
  private val context: Context? get() = appContext.reactContext
  private val saving: Boolean
    get() = (context?.getSystemService(Context.POWER_SERVICE) as? PowerManager)?.isPowerSaveMode == true

  private val watch = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = sendEvent("onPowerSaver", mapOf("on" to saving))
  }
  private var watching = false

  override fun definition() = ModuleDefinition {
    Name("CalmLoops")

    // L'économie de batterie : l'app s'y calme (`src/core/powerSaver.ts`).
    Events("onPowerSaver")
    Function("isPowerSaving") { saving }
    OnStartObserving {
      val context = context ?: return@OnStartObserving
      ContextCompat.registerReceiver(context, watch, IntentFilter(PowerManager.ACTION_POWER_SAVE_MODE_CHANGED), ContextCompat.RECEIVER_NOT_EXPORTED)
      watching = true
    }
    OnStopObserving {
      if (watching) context?.unregisterReceiver(watch)
      watching = false
    }

    View(LoopBarsView::class) {
      Prop("tint") { view: LoopBarsView, tint: Int -> view.tint(tint) }
      Prop("motion") { view: LoopBarsView, motion: BarsMotion -> view.motion = motion }
    }

    View(LoopDotView::class) {
      Prop("tint") { view: LoopDotView, tint: Int -> view.tint(tint) }
      Prop("beating") { view: LoopDotView, beating: Boolean -> view.beating = beating }
    }
  }
}
