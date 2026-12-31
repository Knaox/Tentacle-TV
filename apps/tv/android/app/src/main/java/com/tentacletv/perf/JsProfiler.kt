package com.tentacletv.perf

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import android.util.Log
import com.facebook.hermes.instrumentation.HermesSamplingProfiler
import java.io.File

/**
 * Le PROFIL du fil JavaScript en Release, sur l'appareil — l'app de MESURE seulement
 * (`-PtentaclePerfApp=1`, mode de mesure allumé) : où passe le temps d'un geste, fonction
 * par fonction, sans Metro ni app de développement, qui ne disent rien des vraies durées.
 *
 *   adb shell am broadcast -a com.tentacletv.perf.JS_PROFILE --es do start -p com.tentacletv.mobile.perf
 *   … le geste …
 *   adb shell am broadcast -a com.tentacletv.perf.JS_PROFILE --es do stop -p com.tentacletv.mobile.perf
 *   adb pull /sdcard/Android/data/com.tentacletv.mobile.perf/files/js.cpuprofile
 *
 * Se dépouille par `harness/android-burst/jsHot.mjs`.
 */
internal object JsProfiler {
  private const val ACTION = "com.tentacletv.perf.JS_PROFILE"
  private const val FILE = "js.cpuprofile"
  private var installed = false

  fun install(context: Context) {
    val app = context.applicationContext
    if (installed || !app.packageName.endsWith(".perf")) return
    installed = true
    val filter = IntentFilter(ACTION)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) app.registerReceiver(receiver, filter, Context.RECEIVER_EXPORTED)
    else @Suppress("UnspecifiedRegisterReceiverFlag") app.registerReceiver(receiver, filter)
  }

  private val receiver = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
      if (intent.getStringExtra("do") == "start") {
        HermesSamplingProfiler.enable()
        Log.i("TentaclePerf", "[js-profil] commencé")
        return
      }
      val file = File(context.getExternalFilesDir(null), FILE)
      HermesSamplingProfiler.dumpSampledTraceToFile(file.path)
      Log.i("TentaclePerf", "[js-profil] écrit : ${file.path} (${file.length()} octets)")
    }
  }
}
