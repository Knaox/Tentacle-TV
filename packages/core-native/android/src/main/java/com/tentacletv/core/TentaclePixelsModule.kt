package com.tentacletv.core

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.drawable.BitmapDrawable
import android.graphics.drawable.Drawable
import android.util.Base64
import expo.modules.kotlin.functions.Coroutine
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import expo.modules.kotlin.sharedobjects.SharedRef
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Les pixels d'une image déjà chargée par l'app, réduits à un carré : le moteur en tire ses couleurs
 * (`appearance.learn`). Aucune règle ici, et aucune requête : l'image vient du cache d'`expo-image`.
 * Et l'instant quitté d'un film, découpé dans sa planche de vignettes (`TentacleStill`).
 * Le jumeau de `TentaclePixelsModule.swift`.
 */
class TentaclePixelsModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("TentaclePixels")

    // Hors du fil principal : une fonction asynchrone d'Expo a sa file.
    AsyncFunction("readPixels") { image: SharedRef<Drawable>, side: Int ->
      TentaclePixels.read(image.ref, side)?.let { Base64.encodeToString(it, Base64.NO_WRAP) } ?: ""
    }

    // Tout de suite, sans attendre : une carte sait dès son premier dessin si elle a son instant.
    Function("knownStill") { name: String -> appContext.reactContext?.let { TentacleStill.known(it, name) } }

    AsyncFunction("cutStill") Coroutine { url: String, name: String, cell: List<Int> ->
      val context = appContext.reactContext
      withContext(Dispatchers.IO) { context?.let { TentacleStill.cut(it, url, name, cell) } }
    }
  }
}

internal object TentaclePixels {
  /** Au-delà, le moteur refuse. */
  private val SIDES = 1..256

  /**
   * RGBA droits, `side` × `side`, l'image entière étirée ; `null` si elle ne se lit pas.
   *
   * Chaque pixel rendu est la MOYENNE de sa case, comme le fait le moteur (`appearance::picture::reduce`) : le
   * filtre d'Android ne lit que quatre pixels, et une grande réduction donnerait du bruit.
   */
  fun read(image: Drawable, side: Int): ByteArray? {
    if (side !in SIDES) return null
    val source = bitmapOf(image) ?: return null
    val (width, height) = source.width to source.height
    val full = IntArray(width * height)
    source.getPixels(full, 0, width, 0, 0, width, height)
    val out = ByteArray(side * side * 4)
    var at = 0
    for (row in 0 until side) {
      val ys = span(row, height, side)
      for (column in 0 until side) {
        val xs = span(column, width, side)
        var red = 0L
        var green = 0L
        var blue = 0L
        var alpha = 0L
        for (y in ys) {
          for (x in xs) {
            val argb = full[y * width + x]
            // Une couleur transparente ne compte pas : chacune pèse son opacité.
            val weight = (argb ushr 24).toLong()
            red += (argb shr 16 and 0xff) * weight
            green += (argb shr 8 and 0xff) * weight
            blue += (argb and 0xff) * weight
            alpha += weight
          }
        }
        for (channel in longArrayOf(red, green, blue)) {
          out[at++] = (if (alpha > 0) channel / alpha else 0L).toByte()
        }
        out[at++] = (alpha / (ys.count() * xs.count())).toByte()
      }
    }
    return out
  }

  /** Les pixels d'une case : au moins un, même si l'image est plus petite que `side`. */
  private fun span(index: Int, full: Int, side: Int): IntRange {
    val from = index * full / side
    return from until ((index + 1) * full / side).coerceAtLeast(from + 1).coerceAtMost(full)
  }

  private fun bitmapOf(image: Drawable): Bitmap? {
    val bitmap = (image as? BitmapDrawable)?.bitmap
    if (bitmap != null) {
      // Une image tenue par la carte graphique ne se relit pas : on en prend une copie.
      return if (bitmap.config == Bitmap.Config.ARGB_8888) bitmap else bitmap.copy(Bitmap.Config.ARGB_8888, false)
    }
    // Une image animée, dessinée telle qu'elle est.
    val (width, height) = image.intrinsicWidth to image.intrinsicHeight
    if (width <= 0 || height <= 0) return null
    val drawn = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
    val bounds = image.copyBounds()
    image.setBounds(0, 0, width, height)
    image.draw(Canvas(drawn))
    image.bounds = bounds
    return drawn
  }
}
