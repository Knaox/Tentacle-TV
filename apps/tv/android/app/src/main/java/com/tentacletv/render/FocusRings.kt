package com.tentacletv.render

import android.view.View
import android.view.ViewGroup
import com.tentacletv.R
import java.lang.ref.WeakReference
import java.util.WeakHashMap

/**
 * QUI porte le cadre blanc du focus : un seul écouteur par fenêtre, et rien à
 * parcourir. Une image focalisable (`TentacleFocusFace`) s'inscrit sur sa
 * CIBLE — le premier ancêtre focalisable — par une étiquette ; le focus qui
 * bouge éteint le cadre de l'une et allume celui de l'autre, dans la même
 * image que lui. Un pas du focus ne coûte que ces deux cartes, sans attendre
 * le fil JavaScript (occupé à monter la suite pendant une flèche tenue).
 */
internal object FocusRings {
  private class Root(var lit: WeakReference<TentacleFocusFace>? = null)

  private val roots = WeakHashMap<View, Root>()

  /** L'image `face` entre à l'écran : sa cible la connaît, et l'allume si elle a déjà le focus. */
  fun attach(face: TentacleFocusFace): View? {
    val target = targetOf(face) ?: return null
    target.setTag(R.id.tentacle_focus_face, WeakReference(face))
    watch(face)
    if (target.isFocused) light(face.rootView, face) else face.lit = false
    return target
  }

  fun detach(face: TentacleFocusFace, target: View?) {
    face.lit = false
    if (target != null && faceOf(target) === face) target.setTag(R.id.tentacle_focus_face, null)
  }

  private fun targetOf(face: View): View? {
    var v: Any? = face.parent
    while (v is ViewGroup) {
      if (v.isFocusable && v.descendantFocusability != ViewGroup.FOCUS_AFTER_DESCENDANTS) return v
      v = v.parent
    }
    return null
  }

  @Suppress("UNCHECKED_CAST")
  private fun faceOf(view: View?): TentacleFocusFace? = (view?.getTag(R.id.tentacle_focus_face) as? WeakReference<TentacleFocusFace>)?.get()

  private fun light(root: View?, face: TentacleFocusFace?) {
    val state = roots[root ?: return] ?: return
    val before = state.lit?.get()
    if (before !== face) before?.lit = false
    state.lit = face?.let { WeakReference(it) }
    face?.lit = true
  }

  private fun watch(anyView: View) {
    val root = anyView.rootView ?: return
    if (roots.containsKey(root)) return
    roots[root] = Root()
    val held = WeakReference(root)
    root.viewTreeObserver.addOnGlobalFocusChangeListener { _, new -> light(held.get(), faceOf(new)) }
  }
}
