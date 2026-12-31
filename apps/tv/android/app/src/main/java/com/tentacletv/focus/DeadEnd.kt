package com.tentacletv.focus

import android.os.SystemClock
import android.view.View
import java.lang.ref.WeakReference

/**
 * Le BOUT, sous une flèche tenue : rien au-delà de l'élément focalisé. Le savoir
 * coûte deux parcours de toute la fenêtre (`BeamSearch`), et la tenue le
 * redemandait à chaque pas, quatorze fois par seconde, au bout d'une rangée ou
 * d'une page. La réponse vaut un court instant : une suite qui arrive (une page
 * de titres de plus) rouvre le chemin.
 */
internal object DeadEnd {
  private const val VALID_MS = 300L

  private var view: WeakReference<View>? = null
  private var direction = 0
  private var at = 0L

  fun note(focused: View, direction: Int) {
    view = WeakReference(focused)
    this.direction = direction
    at = SystemClock.uptimeMillis()
  }

  fun holds(focused: View, direction: Int): Boolean =
    view?.get() === focused && this.direction == direction && SystemClock.uptimeMillis() - at < VALID_MS
}
