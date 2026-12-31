package com.tentacletv.render

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.view.View
import android.view.animation.PathInterpolator
import com.facebook.react.uimanager.PixelUtil
import com.facebook.react.uimanager.ThemedReactContext
import com.facebook.react.uimanager.annotations.ReactProp
import com.facebook.react.views.view.ReactViewGroup
import com.facebook.react.views.view.ReactViewManager

/**
 * L'IMAGE d'une carte et son CADRE BLANC, dessinés par le natif (Android TV) :
 * une `View` de React Native (son fond, son arrondi, ses enfants), qui trace le
 * cadre autour d'elle dès que sa cible prend le focus, et l'efface dès qu'elle
 * le perd (`FocusRings`) — dans la même image que le focus, sans passer par
 * React ni par Reanimated. Rien ne grossit sur Android TV : le focus, c'est
 * tout ce que ce cadre dit.
 *
 * `ringExtra` : la carte OUVERTE pousse le bord droit du cadre (`OpenRowMotion`,
 * la piste). `handedOver` : ouverte, son affiche cède à celle, identique, de la
 * carte ouverte dessinée dessous ; le cadre reste.
 *
 * OK enfoncé, l'image s'enfonce d'un cran avec son cadre (l'état « pressed » de
 * sa cible, quand elle en est l'enfant direct).
 */
class TentacleFocusFace(context: Context) : ReactViewGroup(context) {
  var ringRadiusPx = 0f
  var ringWidthPx = 0f
  var ringGapPx = 0f
  var pressedScale = 1f
  var pressMs = 90L

  private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
    style = Paint.Style.STROKE
    color = Color.WHITE
  }
  private var target: View? = null
  private var isDown = false

  init {
    // L'état de la cible (OK enfoncé) lui arrive par héritage : c'est son enfant direct.
    isDuplicateParentStateEnabled = true
  }

  var ringColor: Int
    get() = paint.color
    set(value) {
      paint.color = value
      if (lit) invalidate()
    }

  internal var lit = false
    set(value) {
      if (field == value) return
      field = value
      invalidate()
    }

  internal var ringExtra = 0f
    set(value) {
      if (field == value) return
      field = value
      if (lit) invalidate()
    }

  internal var handedOver = false
    set(value) {
      if (field == value) return
      field = value
      invalidate()
    }

  override fun onAttachedToWindow() {
    super.onAttachedToWindow()
    target = FocusRings.attach(this)
  }

  override fun onDetachedFromWindow() {
    FocusRings.detach(this, target)
    target = null
    super.onDetachedFromWindow()
  }

  override fun drawableStateChanged() {
    super.drawableStateChanged()
    val down = pressedScale != 1f && drawableState.contains(android.R.attr.state_pressed)
    if (down == isDown) return
    isDown = down
    val scale = if (down) pressedScale else 1f
    animate().scaleX(scale).scaleY(scale).setDuration(pressMs).setInterpolator(EASE_OUT).start()
  }

  override fun draw(canvas: Canvas) {
    if (!handedOver) super.draw(canvas) else drawRing(canvas)
  }

  override fun dispatchDraw(canvas: Canvas) {
    if (!handedOver) super.dispatchDraw(canvas)
    drawRing(canvas)
  }

  private fun drawRing(canvas: Canvas) {
    if (!lit || ringWidthPx <= 0f) return
    val out = ringGapPx + ringWidthPx / 2
    val radius = ringRadiusPx + out
    paint.strokeWidth = ringWidthPx
    canvas.drawRoundRect(-out, -out, width + ringExtra + out, height + out, radius, radius, paint)
  }

  private companion object {
    /** `TV_MOTION.curve.out`. */
    val EASE_OUT = PathInterpolator(0.22f, 1f, 0.36f, 1f)
  }
}

class TentacleFocusFaceManager : ReactViewManager() {
  override fun getName(): String = NAME

  override fun createViewInstance(context: ThemedReactContext): ReactViewGroup = TentacleFocusFace(context)

  @ReactProp(name = "ringRadius")
  fun setRingRadius(view: TentacleFocusFace, points: Float) { view.ringRadiusPx = PixelUtil.toPixelFromDIP(points) }

  @ReactProp(name = "ringWidth")
  fun setRingWidth(view: TentacleFocusFace, points: Float) { view.ringWidthPx = PixelUtil.toPixelFromDIP(points) }

  @ReactProp(name = "ringGap")
  fun setRingGap(view: TentacleFocusFace, points: Float) { view.ringGapPx = PixelUtil.toPixelFromDIP(points) }

  @ReactProp(name = "ringColor", customType = "Color")
  fun setRingColor(view: TentacleFocusFace, color: Int?) { view.ringColor = color ?: Color.WHITE }

  @ReactProp(name = "pressedScale", defaultFloat = 1f)
  fun setPressedScale(view: TentacleFocusFace, scale: Float) { view.pressedScale = scale }

  @ReactProp(name = "pressMs", defaultInt = 90)
  fun setPressMs(view: TentacleFocusFace, ms: Int) { view.pressMs = ms.toLong() }

  companion object {
    const val NAME = "TentacleFocusFace"
  }
}
