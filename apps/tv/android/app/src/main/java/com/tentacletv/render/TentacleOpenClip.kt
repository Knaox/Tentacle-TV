package com.tentacletv.render

import android.content.Context
import android.graphics.Outline
import android.view.View
import android.view.ViewOutlineProvider
import com.facebook.react.uimanager.PixelUtil
import com.facebook.react.uimanager.ThemedReactContext
import com.facebook.react.uimanager.annotations.ReactProp
import com.facebook.react.views.view.ReactViewGroup
import com.facebook.react.views.view.ReactViewManager

/**
 * Le DESSIN d'une carte ouverte (Android TV) : posé à sa largeur entière, il ne
 * laisse voir d'abord que l'affiche (`posterWidth`), puis son bord droit s'écarte
 * (`reveal`, poussé par la piste : `OpenRowMotion`). Le bord est le CONTOUR de la
 * vue (`clipToOutline`) : rien ne se retaille ni ne se redessine d'une image à
 * l'autre, le GPU rogne le nœud déjà enregistré.
 */
class TentacleOpenClip(context: Context) : ReactViewGroup(context) {
  private var radiusPx = 0f
  private var posterPx = 0f
  private var extra = 0f

  init {
    outlineProvider = object : ViewOutlineProvider() {
      override fun getOutline(view: View, outline: Outline) {
        outline.setRoundRect(0, 0, (posterPx + extra).toInt().coerceAtMost(view.width), view.height, radiusPx)
      }
    }
    clipToOutline = true
  }

  fun reveal(px: Float) {
    if (px == extra) return
    extra = px
    invalidateOutline()
  }

  fun shape(radius: Float = radiusPx, poster: Float = posterPx) {
    radiusPx = radius
    posterPx = poster
    invalidateOutline()
  }
}

class TentacleOpenClipManager : ReactViewManager() {
  override fun getName(): String = "TentacleOpenClip"

  override fun createViewInstance(context: ThemedReactContext): ReactViewGroup = TentacleOpenClip(context)

  @ReactProp(name = "cornerRadius")
  fun setCornerRadius(view: TentacleOpenClip, points: Float) = view.shape(radius = PixelUtil.toPixelFromDIP(points))

  @ReactProp(name = "posterWidth")
  fun setPosterWidth(view: TentacleOpenClip, points: Float) = view.shape(poster = PixelUtil.toPixelFromDIP(points))
}
