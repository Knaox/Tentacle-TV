package com.tentacletv.perf

import android.graphics.Bitmap
import android.graphics.Rect
import android.graphics.drawable.BitmapDrawable
import android.graphics.drawable.Drawable
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.view.Window
import com.facebook.drawee.drawable.ArrayDrawable
import com.facebook.drawee.drawable.ForwardingDrawable
import com.facebook.react.views.image.ReactImageView
import java.lang.ref.WeakReference

/**
 * Le relevé des IMAGES du mode de mesure (`debug.tentacle.perf` à 2) : à
 * chaque repos, toutes les images montées, leur cadre à l'écran et les pixels
 * réellement décodés. Une image plus grande que son cadre, c'est de la
 * mémoire et du décodage pour rien. À 1 (les mesures de fluidité), il ne
 * tourne pas : parcourir l'arbre prendrait du temps au geste mesuré.
 *
 * Une ligne par image : `[perf-img] cadre décodée mode visible adresse`.
 */
internal object ImageAudit {
  private const val TAG = "TentaclePerf"
  /** Le temps laissé aux images pour arriver après la dernière image dessinée. */
  private const val SETTLE_MS = 900L

  private val main = Handler(Looper.getMainLooper())
  private var window: WeakReference<Window>? = null
  private val pass = Runnable { window?.get()?.decorView?.let(::audit) }

  fun schedule(target: Window?) {
    if (!PerfConfig.imageAudit || target == null) return
    window = WeakReference(target)
    main.removeCallbacks(pass)
    main.postDelayed(pass, SETTLE_MS)
  }

  private fun audit(root: View) {
    var images = 0
    var bytes = 0L
    val seen = HashSet<Bitmap>()
    val lines = ArrayList<String>()
    val visible = Rect()
    walk(root) { view ->
      val bitmap = bitmapOf(view.drawable) ?: return@walk
      images++
      if (seen.add(bitmap)) bytes += bitmap.allocationByteCount
      val shown = view.isShown && view.getGlobalVisibleRect(visible)
      lines += "${view.width}x${view.height} ${bitmap.width}x${bitmap.height} ${bitmap.config} ${if (shown) "vue" else "hors"} ${addressOf(view)}"
    }
    Log.i(TAG, "[perf-img] début $images ${bytes / 1024}")
    for (line in lines) Log.i(TAG, "[perf-img] $line")
    Log.i(TAG, "[perf-img] fin")
  }

  private fun walk(view: View, each: (ReactImageView) -> Unit) {
    if (view is ReactImageView) each(view)
    if (view is ViewGroup) for (i in 0 until view.childCount) walk(view.getChildAt(i), each)
  }

  /** Le bitmap sous les couches de Fresco : fondu, mise à l'échelle, arrondi. */
  private fun bitmapOf(drawable: Drawable?): Bitmap? = when (drawable) {
    null -> null
    is BitmapDrawable -> drawable.bitmap
    is ArrayDrawable -> (0 until drawable.numberOfLayers).firstNotNullOfOrNull { bitmapOf(drawable.getDrawable(it)) }
    is ForwardingDrawable -> bitmapOf(drawable.current.takeIf { it !== drawable })
    else -> roundedBitmap(drawable)
  }

  /** `RoundedBitmapDrawable` de Fresco garde son bitmap pour lui (mesure seulement). */
  private fun roundedBitmap(drawable: Drawable): Bitmap? = try {
    drawable.javaClass.getDeclaredField("mBitmap").apply { isAccessible = true }.get(drawable) as? Bitmap
  } catch (_: Throwable) {
    null
  }

  /** L'adresse demandée : un champ interne de React Native, lu par réflexion (mesure seulement). */
  private fun addressOf(view: ReactImageView): String = try {
    val source = ReactImageView::class.java.declaredMethods.firstOrNull { it.name == "getImageSource" || it.name.startsWith("getImageSource$") }
      ?.apply { isAccessible = true }?.invoke(view)
    source?.javaClass?.getMethod("getSource")?.invoke(source)?.toString() ?: "?"
  } catch (_: Throwable) {
    "?"
  }
}
