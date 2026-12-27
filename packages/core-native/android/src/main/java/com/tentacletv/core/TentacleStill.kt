package com.tentacletv.core

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapRegionDecoder
import android.graphics.Rect
import android.net.Uri
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.util.UUID

/**
 * L'INSTANT QUITTÉ d'un film : une case découpée dans une planche de vignettes (`TentaclePixelsModule`), gardée en petit.
 *
 * Une planche de cent vignettes pèse 1 à 2 Mo, et 23 Mo une fois décodée : dessinée dans chaque carte, elle remplissait la
 * mémoire de l'app. Elle se lit donc UNE fois, on n'en garde que la case (une quinzaine de Ko), et la planche s'oublie.
 * Le jumeau de `TentacleStill.swift`.
 */
internal object TentacleStill {
  /** Autant de cases gardées ; les plus anciennes s'en vont. */
  private const val KEPT = 60
  private const val PATIENCE_MS = 20_000
  private const val QUALITY = 90
  /** `name` devient un nom de fichier : rien qui puisse en sortir. */
  private val PLAIN = Regex("[A-Za-z0-9_-]{1,180}")

  /** Le dossier des caches du système : il peut le vider, la case se redécoupe. */
  private fun place(context: Context, name: String): File? =
    if (PLAIN.matches(name)) File(File(context.cacheDir, "tentacle-stills"), "$name.jpg") else null

  /** La case déjà découpée ; `null` : pas encore. */
  fun known(context: Context, name: String): String? =
    place(context, name)?.takeIf { it.exists() }?.let { Uri.fromFile(it).toString() }

  /** `cell` : colonnes, rangées, colonne, rangée. `null` : la planche ne vient pas, ou ne se lit pas. */
  fun cut(context: Context, url: String, name: String, cell: List<Int>): String? {
    known(context, name)?.let { return it }
    val file = place(context, name) ?: return null
    if (cell.size != 4) return null
    val folder = file.parentFile ?: return null
    folder.mkdirs()
    val sheet = File(folder, "${UUID.randomUUID()}.part")
    return try {
      if (!fetch(url, sheet) || !save(sheet, cell, file)) return null
      forgetOldest(folder)
      Uri.fromFile(file).toString()
    } catch (_: Exception) {
      null
    } finally {
      sheet.delete()
    }
  }

  private fun fetch(url: String, into: File): Boolean {
    val connection = URL(url).openConnection()
    connection.connectTimeout = PATIENCE_MS
    connection.readTimeout = PATIENCE_MS
    try {
      if (connection is HttpURLConnection && connection.responseCode != HttpURLConnection.HTTP_OK) return false
      connection.getInputStream().use { from -> into.outputStream().use { from.copyTo(it) } }
      return true
    } finally {
      (connection as? HttpURLConnection)?.disconnect()
    }
  }

  /** Seule la case se décode : la planche entière n'entre jamais en mémoire. */
  private fun save(sheet: File, cell: List<Int>, file: File): Boolean {
    val (columns, rows, column, row) = cell
    if (columns <= 0 || rows <= 0 || column !in 0 until columns || row !in 0 until rows) return false
    @Suppress("DEPRECATION")
    val decoder = BitmapRegionDecoder.newInstance(sheet.path, false) ?: return false
    val tile = try {
      val (width, height) = decoder.width / columns to decoder.height / rows
      if (width <= 0 || height <= 0) return false
      decoder.decodeRegion(Rect(column * width, row * height, (column + 1) * width, (row + 1) * height), null)
    } finally {
      decoder.recycle()
    } ?: return false
    // À côté, puis à sa place d'un coup : une carte ne lit jamais un fichier à moitié écrit.
    val draft = File(file.parentFile, "${UUID.randomUUID()}.part")
    draft.outputStream().use { tile.compress(Bitmap.CompressFormat.JPEG, QUALITY, it) }
    tile.recycle()
    return draft.renameTo(file) || draft.delete().let { false }
  }

  private fun forgetOldest(folder: File) {
    val files = folder.listFiles() ?: return
    if (files.size > KEPT) files.sortedByDescending { it.lastModified() }.drop(KEPT).forEach { it.delete() }
  }
}
