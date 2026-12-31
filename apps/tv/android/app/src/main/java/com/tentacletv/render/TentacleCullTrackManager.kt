package com.tentacletv.render

import android.view.animation.PathInterpolator
import com.facebook.react.bridge.ReadableArray
import com.facebook.react.uimanager.PixelUtil
import com.facebook.react.uimanager.ThemedReactContext
import com.facebook.react.uimanager.annotations.ReactProp
import com.facebook.react.views.view.ReactViewGroup
import com.facebook.react.views.view.ReactViewManager

/**
 * La piste côté React Native : les props d'une `View`, et celles de ce qu'elle
 * joue. Les valeurs viennent de tv-core et du thème : aucune n'est écrite ici.
 */
class TentacleCullTrackManager : ReactViewManager() {
  override fun getName(): String = "TentacleCullTrack"

  override fun createViewInstance(context: ThemedReactContext): ReactViewGroup = TentacleCullTrack(context)

  /** Les cartes qui s'ouvrent (`OpenRowMotion`) : l'opacité d'une carte passée ; 0, la piste ne joue rien. */
  @ReactProp(name = "pastOpacity", defaultFloat = 0f)
  fun setPastOpacity(view: TentacleCullTrack, opacity: Float) { view.openRow.pastOpacity = opacity }

  @ReactProp(name = "pastMs", defaultInt = 180)
  fun setPastMs(view: TentacleCullTrack, ms: Int) { view.openRow.pastMs = ms.toLong() }

  /** Ce qu'une carte ouverte gagne en largeur, en points. */
  @ReactProp(name = "openShift")
  fun setOpenShift(view: TentacleCullTrack, points: Float) { view.openRow.shift = PixelUtil.toPixelFromDIP(points) }

  @ReactProp(name = "openMs", defaultInt = 280)
  fun setOpenMs(view: TentacleCullTrack, ms: Int) { view.openRow.openMs = ms.toLong() }

  @ReactProp(name = "openCurve")
  fun setOpenCurve(view: TentacleCullTrack, curve: ReadableArray?) {
    bezier(curve)?.let { view.openRow.curve = it }
  }

  /** `[disparue à, entière à, opacité]` : ce qui passe sous la barre s'efface (`UnderRailFade`). */
  @ReactProp(name = "underRail")
  fun setUnderRail(view: TentacleCullTrack, fade: ReadableArray?) {
    val given = fade != null && fade.size() == 3
    view.underRail.goneAt = if (given) PixelUtil.toPixelFromDIP(fade!!.getDouble(0)) else 0f
    view.underRail.wholeAt = if (given) PixelUtil.toPixelFromDIP(fade!!.getDouble(1)) else 0f
    view.underRail.opacity = if (given) fade!!.getDouble(2).toFloat() else 1f
  }

  override fun receiveCommand(root: ReactViewGroup, commandId: String, args: ReadableArray?) {
    val track = root as TentacleCullTrack
    when (commandId) {
      "openCard" -> track.openRow.open(PixelUtil.toPixelFromDIP(args!!.getDouble(0)))
      "closeCard" -> track.openRow.close()
      "rewindRow" -> track.openRow.rewind()
      else -> super.receiveCommand(root, commandId, args)
    }
  }

  private fun bezier(curve: ReadableArray?): PathInterpolator? {
    if (curve == null || curve.size() != 4) return null
    return PathInterpolator(curve.getDouble(0).toFloat(), curve.getDouble(1).toFloat(), curve.getDouble(2).toFloat(), curve.getDouble(3).toFloat())
  }
}
