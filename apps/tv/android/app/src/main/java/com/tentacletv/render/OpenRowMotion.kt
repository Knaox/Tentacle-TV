package com.tentacletv.render

import android.animation.ValueAnimator
import android.view.View
import android.view.ViewGroup
import android.view.animation.PathInterpolator
import com.facebook.react.uimanager.util.ReactFindViewUtil
import com.tentacletv.R
import kotlin.math.abs

/**
 * Le mouvement d'une rangée dont la carte S'OUVRE (tv-core `cards/openCard.ts`),
 * joué par la piste native (`TentacleCullTrack`, Android TV) :
 *
 * - les cartes PASSÉES, à gauche de la dernière focalisée, s'effacent
 *   (`pastOpacity`) — la piste voit le focus arriver, personne ne le lui dit ;
 * - la carte ouverte pousse les SUIVANTES de ce qu'elle a gagné (`shift`),
 *   élargit son cadre blanc et le bord de son dessin (`TentacleOpenClip`), et
 *   son affiche cède à celle du dessin ouvert à partir de `HANDOVER`.
 *
 * Reanimated tenait trois styles et quatre valeurs par carte : une flèche tenue
 * les faisait relire toutes, à chaque pas. Ici UN animateur, qui n'écrit que
 * dans les cartes proches de l'écran, et rien au repos.
 *
 * Une carte se reconnaît à sa PLACE (son bord gauche dans la piste), jamais à
 * son rang d'enfant : les vues d'une rangée se recyclent.
 *
 * L'ouverture se demande (`open`) quand son dessin est monté. Le focus parti sur
 * une autre carte de la rangée la referme aussitôt, sans attendre React.
 */
internal class OpenRowMotion(private val track: ViewGroup) {
  var shift = 0f
  var openMs = 280L
  var pastMs = 180L
  var pastOpacity = 0f
  var curve = PathInterpolator(0.22f, 1f, 0.36f, 1f)

  private var anchor = 0f
  /** Le bord gauche de la carte ouverte ; négatif : aucune. */
  private var openLeft = NONE
  private var progress = 0f
  private var goal = 0f
  private var animator: ValueAnimator? = null
  /** L'image de la carte ouverte, habillée : une autre carte prend sa place, elle se déshabille. */
  private var dressed: TentacleFocusFace? = null

  /** Ce que la piste joue pour elle : rien sans cartes qui s'ouvrent. */
  val active: Boolean get() = pastOpacity > 0f

  private fun leftOf(child: View) = child.left.toFloat()

  fun onChildFocused(child: View) {
    if (!active) return
    anchor = leftOf(child)
    if (openLeft >= 0f && !isAt(child, openLeft)) close()
    applyPast(animate = true)
  }

  /** La carte focalisée est passée ailleurs dans la rangée sans que le focus ne bouge. */
  fun onFocusedMoved(child: View) {
    if (!active) return
    anchor = leftOf(child)
    applyPast(animate = false)
  }

  private fun isAt(child: View, left: Float) = abs(leftOf(child) - left) < 1f

  /**
   * Des cartes sont arrivées, ou des vues recyclées ont changé de place : ELLES prennent l'état
   * de la rangée d'emblée ; les autres finissent le fondu qu'elles jouent.
   */
  fun settle() {
    if (!active) return
    // La liste a raccourci sous la dernière carte focalisée : la rangée se cale sur la nouvelle dernière.
    val last = (0 until track.childCount).maxOfOrNull { leftOf(track.getChildAt(it)) } ?: return
    if (anchor > last) {
      anchor = last
      applyPast(animate = false)
    }
    for (index in 0 until track.childCount) {
      val child = track.getChildAt(index)
      if (child.getTag(PLACE_TAG) == child.left) continue
      child.setTag(PLACE_TAG, child.left)
      fade(child, animate = false)
    }
    applyOpen()
  }

  /** La rangée revient à son début, hors de l'écran : tout se pose. */
  fun rewind() {
    if (!active) return
    anchor = 0f
    applyPast(animate = false)
  }

  /** La carte posée à `left` s'ouvre : son dessin est monté dessous. */
  fun open(left: Float) {
    if (abs(openLeft - left) >= 1f) {
      stop()
      progress = 0f
      openLeft = left
      applyOpen()
    }
    run(1f)
  }

  /** Demandée deux fois (la piste voit partir le focus, React le lui redit) : une seule fermeture. */
  fun close() {
    if (openLeft >= 0f && !(goal == 0f && animator != null)) run(0f)
  }

  /** La piste quitte l'écran : ce qui bougeait se pose. Ce qui est ouvert le reste : la page peut revenir. */
  fun rest() {
    if (animator == null) return
    stop()
    progress = goal
    finish()
  }

  private fun stop() {
    animator?.removeAllUpdateListeners()
    animator?.cancel()
    animator = null
  }

  private fun run(to: Float) {
    stop()
    goal = to
    if (openMs <= 0L || !ValueAnimator.areAnimatorsEnabled()) {
      progress = to
      return finish()
    }
    animator = ValueAnimator.ofFloat(progress, to).apply {
      duration = openMs
      interpolator = curve
      addUpdateListener {
        progress = it.animatedValue as Float
        if (it.animatedFraction >= 1f) finish() else applyOpen()
      }
      start()
    }
  }

  private fun finish() {
    animator = null
    applyOpen()
    if (progress <= 0f) openLeft = NONE
  }

  private fun applyOpen() {
    val at = openLeft
    val moved = shift * progress
    var opened: View? = null
    for (index in 0 until track.childCount) {
      val child = track.getChildAt(index)
      val here = at >= 0f && isAt(child, at)
      if (here) opened = child
      val x = if (at >= 0f && !here && leftOf(child) > at) moved else 0f
      if (child.translationX != x) child.translationX = x
    }
    dress(opened, moved)
  }

  /** La carte ouverte elle-même : le bord de son dessin, son cadre, son affiche qui cède. */
  private fun dress(child: View?, extra: Float) {
    val face = child?.let { ReactFindViewUtil.findView(it, FACE_ID) as? TentacleFocusFace }
    if (face !== dressed) {
      dressed?.let {
        it.ringExtra = 0f
        it.handedOver = false
      }
      dressed = face
    }
    face?.ringExtra = extra
    face?.handedOver = progress >= HANDOVER
    child?.let { ReactFindViewUtil.findView(it, CLIP_ID) as? TentacleOpenClip }?.reveal(extra)
  }

  private fun applyPast(animate: Boolean) {
    for (index in 0 until track.childCount) fade(track.getChildAt(index), animate)
  }

  private fun fade(child: View, animate: Boolean) {
    val target = if (leftOf(child) < anchor) pastOpacity else 1f
    val state = child.getTag(PAST_TAG) as? Float ?: 1f
    if (state == target && (animate || child.alpha == target)) return
    child.setTag(PAST_TAG, target)
    child.animate().cancel()
    if (animate && pastMs > 0L && !DrawCulling.isFar(child)) {
      child.animate().alpha(target).setDuration(pastMs).setInterpolator(curve).start()
    } else {
      child.alpha = target
    }
  }

  companion object {
    private const val NONE = -1f
    private const val HANDOVER = 0.6f
    private val PAST_TAG = R.id.tentacle_past_opacity
    private val PLACE_TAG = R.id.tentacle_track_place
    /** Les `nativeID` que la carte pose (`openRow/SlotCard`, `openRow/SlotVisual`). */
    const val FACE_ID = "open:face"
    const val CLIP_ID = "open:clip"
  }
}
