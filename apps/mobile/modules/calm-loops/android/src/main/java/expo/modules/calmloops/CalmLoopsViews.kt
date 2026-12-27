package expo.modules.calmloops

import android.animation.Animator
import android.animation.Keyframe
import android.animation.ObjectAnimator
import android.animation.PropertyValuesHolder
import android.animation.TimeInterpolator
import android.animation.ValueAnimator
import android.content.Context
import android.graphics.drawable.GradientDrawable
import android.view.View
import android.view.animation.AccelerateDecelerateInterpolator
import android.view.animation.LinearInterpolator
import expo.modules.kotlin.AppContext
import expo.modules.kotlin.views.ExpoView
import kotlin.math.roundToInt

/**
 * Une vue dont la boucle ne tourne que si on la voit : fenêtre cachée, écran éteint, vue détachée, plus aucun réveil. Seules
 * une échelle ou une opacité bougent : le système recompose la vue sans la redessiner.
 */
abstract class LoopView(context: Context, appContext: AppContext) : ExpoView(context, appContext) {
  private var running: List<Animator> = emptyList()

  /** Les boucles à jouer maintenant ; vide : rien ne bouge. */
  protected abstract fun loops(): List<Animator>

  protected fun play() {
    running.forEach { it.cancel() }
    running = if (isShown && windowVisibility == View.VISIBLE) loops().onEach { it.start() } else emptyList()
  }

  override fun onVisibilityAggregated(isVisible: Boolean) {
    super.onVisibilityAggregated(isVisible)
    play()
  }

  override fun onDetachedFromWindow() {
    super.onDetachedFromWindow()
    running.forEach { it.cancel() }
    running = emptyList()
  }

  protected fun dp(value: Float): Float = value * resources.displayMetrics.density
}

/** Les trois barres du titre en cours. */
class LoopBarsView(context: Context, appContext: AppContext) : LoopView(context, appContext) {
  private val paint = List(WAITS.size) { GradientDrawable().apply { cornerRadius = dp(WIDTH) / 2 } }
  private val bars = paint.map { face -> View(context).apply { background = face; scaleY = LOW } }

  var motion = BarsMotion.STILL
    set(value) {
      if (field == value) return
      field = value
      play()
    }

  init {
    bars.forEach(::addView)
  }

  fun tint(color: Int) = paint.forEach { it.setColor(color) }

  override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
    val height = bottom - top
    bars.forEachIndexed { rank, bar ->
      val x = (rank * dp(WIDTH + GAP)).toInt()
      bar.layout(x, 0, x + dp(WIDTH).toInt(), height)
      bar.pivotY = height.toFloat()
    }
  }

  override fun loops(): List<Animator> = when (motion) {
    BarsMotion.STILL -> emptyList<Animator>().also { bars.forEach { it.scaleY = LOW } }
    BarsMotion.REST -> bars.map { ObjectAnimator.ofFloat(it, View.SCALE_Y, LOW).setDuration(REST_MS) }
    BarsMotion.DANCE -> bars.zip(WAITS) { bar, wait ->
      val whole = wait + 2 * CLIMB_MS
      val ease = AccelerateDecelerateInterpolator()
      val steps = listOfNotNull(
        Keyframe.ofFloat(0f, LOW),
        // La première n'attend pas : deux étapes au même instant feraient une échelle « pas un nombre », et l'app tomberait.
        if (wait > 0) Keyframe.ofFloat(wait.toFloat() / whole, LOW) else null,
        Keyframe.ofFloat((wait + CLIMB_MS).toFloat() / whole, 1f).apply { interpolator = ease },
        Keyframe.ofFloat(1f, LOW).apply { interpolator = ease },
      ).toTypedArray()
      ObjectAnimator.ofPropertyValuesHolder(bar, PropertyValuesHolder.ofKeyframe(View.SCALE_Y, *steps)).apply {
        duration = whole
        interpolator = LinearInterpolator()
        repeatCount = ValueAnimator.INFINITE
      }
    }
  }

  private companion object {
    const val WIDTH = 3f
    const val GAP = 2f
    const val LOW = 0.4f
    const val CLIMB_MS = 420L
    const val REST_MS = 160L

    /** Chacune attend un peu avant de remonter : elles ne sont jamais ensemble. */
    val WAITS = listOf(0L, 180L, 90L)
  }
}

/** Le point d'un transfert en cours : il s'efface aux deux tiers et revient. */
class LoopDotView(context: Context, appContext: AppContext) : LoopView(context, appContext) {
  private val paint = GradientDrawable().apply { shape = GradientDrawable.OVAL }
  private val dot = View(context).apply { background = paint }

  var beating = false
    set(value) {
      if (field == value) return
      field = value
      play()
    }

  init {
    addView(dot)
  }

  fun tint(color: Int) = paint.setColor(color)

  override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) = dot.layout(0, 0, right - left, bottom - top)

  override fun loops(): List<Animator> {
    dot.alpha = 1f
    if (!beating) return emptyList()
    val beat = ObjectAnimator.ofFloat(dot, View.ALPHA, 1f, 0.3f).apply {
      duration = 800
      // Une opacité qui ne change pas ne redessine rien : vingt pas par seconde au plus, au lieu d'un écran refait à chaque
      // rafraîchissement aussi longtemps qu'un film arrive.
      interpolator = TimeInterpolator { at -> (EASE.getInterpolation(at) * STEPS).roundToInt() / STEPS }
      repeatCount = ValueAnimator.INFINITE
      repeatMode = ValueAnimator.REVERSE
    }
    return listOf(beat)
  }

  private companion object {
    const val STEPS = 16f
    val EASE = AccelerateDecelerateInterpolator()
  }
}
