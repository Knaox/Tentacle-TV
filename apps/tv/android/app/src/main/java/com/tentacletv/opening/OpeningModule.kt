package com.tentacletv.opening

import android.graphics.Rect
import android.os.Handler
import android.os.Looper
import android.view.Choreographer
import android.view.View
import android.view.ViewGroup
import com.facebook.drawee.view.DraweeView
import com.facebook.react.bridge.Promise
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.bridge.ReactContextBaseJavaModule
import com.facebook.react.bridge.ReactMethod
import com.tentacletv.boot.BootSoundModule

/**
 * `TentacleOpening`, le jumeau Android de `TentacleOpening.m` : le JavaScript dit
 * quand l'ouverture part (`OpeningOverlay`), le natif tient l'heure.
 */
class OpeningModule(reactContext: ReactApplicationContext) : ReactContextBaseJavaModule(reactContext) {
  private val main = Handler(Looper.getMainLooper())
  private val seen = Rect()

  override fun getName(): String = "TentacleOpening"

  /** Depuis combien de ms elle se joue ; -1 : elle ne se joue pas. */
  @ReactMethod(isBlockingSynchronousMethod = true)
  fun elapsed(): Double = OpeningOverlay.current?.elapsed?.toDouble() ?: -1.0

  @ReactMethod
  fun wear(ground: Double, ink: Double) {
    val (groundColor, inkColor) = ground.toLong().toInt() to ink.toLong().toInt()
    OpeningOverlay.keepColors(reactApplicationContext, groundColor, inkColor)
    main.post { OpeningOverlay.current?.wear(groundColor, inkColor) }
  }

  /**
   * `soundLeadMs` : du début du fichier au « ta » (-1 : en silence). `soundAheadMs` :
   * ce que la sortie demande d'avance. `imagesMs` : ce qu'on attend au plus les
   * images encore vides de la page.
   */
  @ReactMethod
  fun leave(fadeMs: Double, soundLeadMs: Double, soundAheadMs: Double, imagesMs: Double, promise: Promise) {
    main.post { whenDrawn(imagesMs.toLong(), 0) { depart(fadeMs.toLong(), soundLeadMs, soundAheadMs.toLong(), promise) } }
  }

  /** La page se découvre complète : ses images à l'écran d'abord, un temps borné. */
  private fun whenDrawn(left: Long, waited: Long, go: () -> Unit) {
    val overlay = OpeningOverlay.current
    val page = (overlay?.parent as? ViewGroup)?.getChildAt(0)
    if (left <= 0 || page == null || !hasEmptyImage(page, if (waited < SMALL_WITHIN) 0 else page.width * page.height / 4)) return go()
    main.postDelayed({ whenDrawn(left - IMAGES_EVERY, waited + IMAGES_EVERY, go) }, IMAGES_EVERY)
  }

  private fun depart(fadeMs: Long, soundLeadMs: Double, soundAheadMs: Long, promise: Promise) {
    val overlay = OpeningOverlay.current ?: return promise.resolve(null)
    val wait = maxOf(OpeningOverlay.POSED_AT - overlay.elapsed, soundAheadMs, 0L)
    if (soundLeadMs >= 0) {
      // Par son nom : par sa classe, React Native exige une annotation que ce module n'a pas, et l'app tombait.
      (reactApplicationContext.getNativeModule("TentacleBootSound") as? BootSoundModule)?.playAt(System.nanoTime() / 1e6 + wait - soundLeadMs)
    }
    // Au début d'une image : la page que React vient de monter est dessinée avant que le fondu ne parte.
    main.postDelayed({ Choreographer.getInstance().postFrameCallback { overlay.leave(fadeMs) { promise.resolve(null) } } }, wait)
  }

  /** Une image à l'écran, d'au moins `area` pixels, demandée et pas encore là. */
  private fun hasEmptyImage(view: View, area: Int): Boolean {
    if (view.visibility != View.VISIBLE) return false
    if (view is DraweeView<*>) return view.getGlobalVisibleRect(seen) && seen.width() * seen.height() >= area && isLoading(view)
    return view is ViewGroup && (0 until view.childCount).any { hasEmptyImage(view.getChildAt(it), area) }
  }

  /** Fresco ne dit l'état d'une image que dans sa description : demandée, ni reçue ni refusée. */
  private fun isLoading(view: DraweeView<*>): Boolean {
    val state = view.controller?.toString() ?: return false
    return "isRequestSubmitted=true" in state && "hasFetchFailed=false" in state && "fetchedImage=0" in state
  }

  private companion object {
    const val IMAGES_EVERY = 34L
    /** Une vignette qui manque se remarque peu, et une page lente en a beaucoup : passé ce délai, on n'attend plus que les grandes. */
    const val SMALL_WITHIN = 500L
  }
}
