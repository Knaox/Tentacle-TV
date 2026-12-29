package expo.modules.octaveaudio

import android.content.Context
import android.content.SharedPreferences
import java.io.File

/**
 * Ce que le widget d'Octave garde pour se dessiner et rouvrir : la même forme que sur iPhone (`OctaveWidgetData.swift`).
 * Jamais un jeton, jamais l'adresse d'un serveur : la pochette y est une image, déjà réduite. Vidé quand le compte change ou
 * s'en va (`OctaveWidget.clear`).
 */
internal data class WidgetNow(
    val key: String,
    val title: String,
    val artist: String?,
    val playing: Boolean,
    /** Un suivant existe : sinon le widget n'en propose pas. */
    val hasNext: Boolean,
    /** La couleur moyenne de la pochette ; `null` : elle n'est pas (encore) là. */
    val tint: Int? = null,
)

internal object OctaveWidgetStore {
    // ⚠️ Ces clés restent sur l'appareil : elles ne se renomment pas.
    private const val FILE = "octave_widget"
    private const val KEY = "key"
    private const val TITLE = "title"
    private const val ARTIST = "artist"
    private const val PLAYING = "playing"
    private const val HAS_NEXT = "hasNext"
    private const val TINT = "tint"

    private fun prefs(context: Context): SharedPreferences = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    fun coverFile(context: Context) = File(context.noBackupFilesDir, "octave-widget-cover.jpg")

    fun read(context: Context): WidgetNow? = prefs(context).run {
        val key = getString(KEY, null) ?: return null
        WidgetNow(
            key, getString(TITLE, null).orEmpty(), getString(ARTIST, null), getBoolean(PLAYING, false), getBoolean(HAS_NEXT, false),
            if (contains(TINT)) getInt(TINT, 0) else null,
        )
    }

    fun write(context: Context, now: WidgetNow) = prefs(context).edit().run {
        clear()
        putString(KEY, now.key)
        putString(TITLE, now.title)
        putString(ARTIST, now.artist)
        putBoolean(PLAYING, now.playing)
        putBoolean(HAS_NEXT, now.hasNext)
        now.tint?.let { putInt(TINT, it) }
        apply()
    }

    fun clear(context: Context) {
        prefs(context).edit().clear().apply()
        coverFile(context).delete()
    }
}
