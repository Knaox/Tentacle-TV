package com.tentacletv.opening

import android.animation.Animator
import android.animation.AnimatorListenerAdapter
import android.animation.ArgbEvaluator
import android.animation.ObjectAnimator
import android.animation.ValueAnimator
import android.app.Activity
import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.os.SystemClock
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.view.animation.PathInterpolator
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.TextView
import com.tentacletv.R
import com.tentacletv.render.TentacleSpinnerView
import kotlin.math.roundToInt

/**
 * L'OUVERTURE de l'app (artefact « Mue TV », page 01), jumelle de
 * `ios/TentacleTV/TentacleOpening.m` : posée par-dessus React dès la création de
 * l'activité. Le JavaScript met plusieurs secondes à charger sur une petite
 * box : la mascotte est déjà là, au lieu d'un écran vide, et son arrivée est
 * finie quand la première page se monte — rien ne la fait plus saccader.
 *
 * Plus légère que sur l'Apple TV : rien ne se déplace ni ne grandit (le trait
 * `RENDER.travel`), que des opacités. Trois dessins, aucun calque à part
 * (`hasOverlappingRendering` faux : l'opacité se multiplie dans chacun). Elle ne
 * prend ni le focus ni les touches, et disparaît de l'arbre une fois partie.
 *
 * Les temps sont ceux de `redesign/screens/overlays/openingTiming.ts`.
 */
class OpeningOverlay private constructor(context: Context) : FrameLayout(context) {
  private val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
  private val mascot = ImageView(context)
  private val name = TextView(context)
  private var waiting = false
  private var ground = INK
  private var turning: ValueAnimator? = null
  private val startedAt = SystemClock.uptimeMillis()
  private var leaving = false

  private fun dp(value: Float): Int = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value, resources.displayMetrics).roundToInt()

  init {
    isFocusable = false
    descendantFocusability = FOCUS_BLOCK_DESCENDANTS
    importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
    setBackgroundColor(INK)
    // La colonne centrée d'`OpeningView` : la mascotte, trente points, le nom dans sa boîte de 1,2 corps.
    val box = (NAME_SIZE * 1.2f).roundToInt()
    val pull = (NAME_SIZE * (0.98f - 1.2f) / 2).roundToInt()
    val height = MASCOT + GAP + box + 2 * pull
    mascot.setImageResource(R.drawable.opening_mascot)
    addView(mascot, LayoutParams(dp(MASCOT), dp(MASCOT), Gravity.CENTER).apply { topMargin = dp((MASCOT - height) / 2) })
    name.text = NAME
    name.typeface = runCatching { Typeface.createFromAsset(context.assets, FONT) }.getOrDefault(Typeface.DEFAULT_BOLD)
    name.setTextSize(TypedValue.COMPLEX_UNIT_DIP, NAME_SIZE)
    name.letterSpacing = NAME_TRACKING / NAME_SIZE
    name.includeFontPadding = false
    name.gravity = Gravity.CENTER
    name.setTextColor(prefs.getInt(KEY_INK, OFFICE_INK))
    val nameCenter = MASCOT + GAP + pull + box / 2f - height / 2
    addView(name, LayoutParams(LayoutParams.MATCH_PARENT, dp(box.toFloat()), Gravity.CENTER).apply { topMargin = dp(nameCenter) })
  }

  override fun hasOverlappingRendering(): Boolean = false

  val elapsed: Long get() = SystemClock.uptimeMillis() - startedAt

  private fun arrive() {
    appear(mascot, 0, MASCOT_MS, EASE)
    appear(name, NAME_AT, NAME_MS, CSS_EASE)
    turnTo(prefs.getInt(KEY_GROUND, OFFICE_GROUND), MASCOT_MS)
    postDelayed({ showWaiting() }, WAITING_AT)
    postDelayed({ leave(LEAVE_MS) {} }, FORGOTTEN_AT)
  }

  private fun appear(view: android.view.View, delay: Long, during: Long, curve: PathInterpolator) {
    view.alpha = 0f
    ObjectAnimator.ofFloat(view, ALPHA, 0f, 1f).apply {
      startDelay = delay
      duration = during
      interpolator = curve
      start()
    }
  }

  /** De l'encre de l'écran de lancement au fond des pages : aucun éclair entre les deux. */
  private fun turnTo(color: Int, during: Long) {
    if (color == ground) return
    val from = turning?.animatedValue as? Int ?: ground
    turning?.cancel()
    ground = color
    turning = ValueAnimator.ofObject(ArgbEvaluator(), from, color).apply {
      duration = during
      interpolator = EASE
      addUpdateListener { setBackgroundColor(it.animatedValue as Int) }
      start()
    }
  }

  private fun showWaiting() {
    if (leaving || waiting) return
    waiting = true
    val spinner = TentacleSpinnerView(context)
    spinner.color = name.currentTextColor
    addView(spinner, LayoutParams(dp(SPINNER), dp(SPINNER), Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL).apply { bottomMargin = dp(168f - SPINNER / 2) })
    spinner.alpha = 0f
    spinner.animate().alpha(0.7f).setDuration(300).start()
  }

  /** Le fond et l'encre de la page : pour cette ouverture, et pour celle du prochain lancement. */
  fun wear(groundColor: Int, inkColor: Int) {
    if (leaving) return
    name.setTextColor(inkColor)
    turnTo(groundColor, maxOf(300L, MASCOT_MS - elapsed))
  }

  fun leave(during: Long, done: () -> Unit) {
    if (leaving) return done()
    leaving = true
    animate().alpha(0f).setDuration(during).setInterpolator(CSS_EASE).setListener(object : AnimatorListenerAdapter() {
      override fun onAnimationEnd(animation: Animator) {
        // Jamais pendant le dessin de la fenêtre : la vue s'ôte au tour suivant.
        post {
          turning?.cancel()
          (parent as? ViewGroup)?.removeView(this@OpeningOverlay)
          if (current === this@OpeningOverlay) current = null
          done()
        }
      }
    }).start()
  }

  companion object {
    private const val PREFS = "tentacle_opening"
    private const val KEY_GROUND = "ground"
    private const val KEY_INK = "ink"
    private const val NAME = "Tentacle TV"
    private const val FONT = "fonts/BricolageCondensedMid-W800.ttf"
    private const val MASCOT = 430f
    private const val GAP = 30f
    private const val SPINNER = 64f
    private const val NAME_SIZE = 62f
    private const val NAME_TRACKING = -0.6944f // `midTracking(62)`, `redesign/theme/tokens.ts`
    private const val MASCOT_MS = 900L
    private const val NAME_AT = 500L
    private const val NAME_MS = 500L
    const val POSED_AT = 1000L
    private const val LEAVE_MS = 320L
    private const val WAITING_AT = 2600L
    /** Le JavaScript n'a jamais répondu : elle se retire quand même. */
    private const val FORGOTTEN_AT = 25_000L
    /** L'encre de l'écran de lancement (`BOOT_INK`). */
    private val INK = Color.rgb(13, 11, 19)
    /** Le premier lancement : `bg` et `ink` du thème d'office (« Encre », `@tentacle-tv/theme`). */
    private val OFFICE_GROUND = Color.rgb(0x18, 0x0A, 0x2C)
    private val OFFICE_INK = Color.rgb(0xF7, 0xF5, 0xFE)
    private val EASE = PathInterpolator(0.23f, 1f, 0.32f, 1f)
    private val CSS_EASE = PathInterpolator(0.25f, 0.1f, 0.25f, 1f)

    /** Celle qui se joue. Fil d'interface seulement, sauf pour la lire. */
    @Volatile var current: OpeningOverlay? = null
      private set

    @Volatile private var played = false

    /** À la création de l'activité ; une seule fois par processus, jamais animations coupées. */
    fun play(activity: Activity) {
      if (played) return
      played = true
      if (!ValueAnimator.areAnimatorsEnabled()) return
      val overlay = OpeningOverlay(activity)
      (activity.window.decorView as ViewGroup).addView(overlay, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
      current = overlay
      overlay.arrive()
    }

    fun keepColors(context: Context, ground: Int, ink: Int) {
      context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putInt(KEY_GROUND, ground).putInt(KEY_INK, ink).apply()
    }
  }
}
