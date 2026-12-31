package com.tentacletv.render

import android.view.ViewGroup

/**
 * Une vignette passée sous la barre repliée S'EFFACE (`rows/PassingCell`) :
 * entière tant que son bord gauche est à `wholeAt` de l'écran ou au-delà,
 * à `opacity` dès `goneAt`. Posé par la piste avant chaque image, d'après la
 * place des cartes à ce moment : ni évènement de défilement, ni valeur animée.
 */
internal class UnderRailFade {
  var goneAt = 0f
  var wholeAt = 0f
  var opacity = 1f

  val active: Boolean get() = wholeAt > goneAt

  fun apply(track: ViewGroup, originX: Int) {
    for (index in 0 until track.childCount) {
      val child = track.getChildAt(index)
      val at = originX + child.left
      val shown = ((at - goneAt) / (wholeAt - goneAt)).coerceIn(0f, 1f)
      val alpha = opacity + (1f - opacity) * shown
      if (child.alpha != alpha) child.alpha = alpha
    }
  }
}
