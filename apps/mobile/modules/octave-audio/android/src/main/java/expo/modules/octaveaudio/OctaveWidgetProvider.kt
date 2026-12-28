package expo.modules.octaveaudio

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.util.SizeF
import android.view.View
import android.widget.RemoteViews
import androidx.core.graphics.ColorUtils

/**
 * Le mini-lecteur de l'écran d'accueil, selon la place qu'on lui donne : une bande (pochette, titre, lecture, suivant), un carré,
 * ou, quand il n'y a ni largeur ni hauteur, le titre et son bouton.
 */
class OctaveWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        draw(context, manager, ids)
        if (OctaveWidgetStore.read(context)?.tint == null) OctaveWidget.readCover(context.applicationContext)
    }

    override fun onAppWidgetOptionsChanged(context: Context, manager: AppWidgetManager, id: Int, options: Bundle) =
        draw(context, manager, intArrayOf(id))

    internal companion object {
        /** En dessous, le titre n'aurait plus de place entre la pochette et les boutons. */
        private const val STRIP_FROM_DP = 200
        /** En dessous, le carré couperait son bouton. */
        private const val SQUARE_FROM_DP = 110

        private enum class Shape { STRIP, SQUARE, TINY }

        private fun ids(context: Context): IntArray =
            AppWidgetManager.getInstance(context)?.getAppWidgetIds(ComponentName(context, OctaveWidgetProvider::class.java)) ?: IntArray(0)

        fun isPlaced(context: Context): Boolean = ids(context).isNotEmpty()

        fun draw(context: Context) {
            val placed = ids(context)
            if (placed.isNotEmpty()) draw(context, AppWidgetManager.getInstance(context), placed)
        }

        private fun draw(context: Context, manager: AppWidgetManager, ids: IntArray) {
            val now = OctaveWidgetStore.read(context)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                // Le lanceur prend la plus grande qui tient : la bande est donc dite aussi pour un widget large ET haut.
                val strip = face(context, now, Shape.STRIP)
                val wide = STRIP_FROM_DP.toFloat()
                val tall = SQUARE_FROM_DP.toFloat()
                val views = mapOf(SizeF(90f, 40f) to face(context, now, Shape.TINY), SizeF(90f, tall) to face(context, now, Shape.SQUARE), SizeF(wide, 40f) to strip, SizeF(wide, tall) to strip)
                manager.updateAppWidget(ids, RemoteViews(views))
                return
            }
            for (id in ids) {
                val options = manager.getAppWidgetOptions(id)
                val shape = when {
                    options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, STRIP_FROM_DP) >= STRIP_FROM_DP -> Shape.STRIP
                    // Debout, un widget a sa hauteur MAXIMALE (la minimale est celle du téléphone couché).
                    options.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT, 0) >= SQUARE_FROM_DP -> Shape.SQUARE
                    else -> Shape.TINY
                }
                manager.updateAppWidget(id, face(context, now, shape))
            }
        }

        private fun face(context: Context, now: WidgetNow?, shape: Shape): RemoteViews {
            val views = RemoteViews(context.packageName, if (shape == Shape.SQUARE) R.layout.octave_widget_square else R.layout.octave_widget_strip)
            views.setTextViewText(R.id.octave_title, now?.title?.ifEmpty { null } ?: context.getString(R.string.octave_widget_name))
            views.setTextViewText(R.id.octave_artist, now?.artist ?: if (now == null) context.getString(R.string.octave_widget_empty) else "")
            val cover = now?.tint?.let { OctaveWidgetCover.rounded(context) }
            if (cover != null) views.setImageViewBitmap(R.id.octave_cover, cover) else views.setImageViewResource(R.id.octave_cover, R.drawable.octave_widget_note)
            views.setViewVisibility(R.id.octave_cover, if (shape == Shape.TINY) View.GONE else View.VISIBLE)
            paint(context, views, now?.tint, bare = cover == null)

            val live = now != null
            views.setViewVisibility(R.id.octave_play, if (live) View.VISIBLE else View.GONE)
            views.setViewVisibility(R.id.octave_next, if (now?.hasNext == true && shape != Shape.TINY) View.VISIBLE else View.GONE)
            views.setImageViewResource(R.id.octave_play, if (now?.playing == true) R.drawable.octave_widget_pause else R.drawable.octave_widget_play)
            views.setContentDescription(R.id.octave_play, context.getString(if (now?.playing == true) R.string.octave_widget_pause else R.string.octave_widget_play))
            views.setOnClickPendingIntent(R.id.octave_root, touch(context, OctaveWidgetActivity.OPEN))
            views.setOnClickPendingIntent(R.id.octave_play, touch(context, OctaveWidgetActivity.TOGGLE))
            views.setOnClickPendingIntent(R.id.octave_next, touch(context, OctaveWidgetActivity.NEXT))
            return views
        }

        /** Le fond prend la couleur de la pochette : pâle en clair, profonde en sombre ; l'encre s'y lit toujours. */
        private fun paint(context: Context, views: RemoteViews, tint: Int?, bare: Boolean) {
            val hsl = FloatArray(3).also { ColorUtils.colorToHSL(tint ?: DEFAULT_TINT, it) }
            val hue = hsl[0]
            val colour = hsl[1]
            fun at(saturation: Float, light: Float) = ColorUtils.HSLToColor(floatArrayOf(hue, saturation, light))
            val day = Ink(at(minOf(colour, 0.45f), 0.89f), at(minOf(colour, 0.4f), 0.13f), at(minOf(colour, 0.3f), 0.32f))
            val night = Ink(at(minOf(colour, 0.5f), 0.15f), at(minOf(colour, 0.3f), 0.96f), at(minOf(colour, 0.25f), 0.76f))
            colour(context, views, R.id.octave_ground, FILTER, day.ground, night.ground)
            colour(context, views, R.id.octave_title, TEXT, day.ink, night.ink)
            colour(context, views, R.id.octave_artist, TEXT, day.soft, night.soft)
            colour(context, views, R.id.octave_play, FILTER, day.ink, night.ink)
            colour(context, views, R.id.octave_next, FILTER, day.ink, night.ink)
            if (bare) colour(context, views, R.id.octave_cover, FILTER, day.soft, night.soft)
            else views.setInt(R.id.octave_cover, FILTER, 0)
        }

        private fun colour(context: Context, views: RemoteViews, id: Int, method: String, day: Int, night: Int) {
            // Android 12 : le lanceur garde les deux et change seul avec le thème.
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) return views.setColorInt(id, method, day, night)
            val dark = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
            views.setInt(id, method, if (dark) night else day)
        }

        private fun touch(context: Context, gesture: String): PendingIntent {
            val intent = Intent(context, OctaveWidgetActivity::class.java).setAction(gesture).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_NO_ANIMATION)
            return PendingIntent.getActivity(context, 0, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        }

        private class Ink(val ground: Int, val ink: Int, val soft: Int)

        private const val FILTER = "setColorFilter"
        private const val TEXT = "setTextColor"
        private const val DEFAULT_TINT = 0xFF8B5CF6.toInt()
    }
}
