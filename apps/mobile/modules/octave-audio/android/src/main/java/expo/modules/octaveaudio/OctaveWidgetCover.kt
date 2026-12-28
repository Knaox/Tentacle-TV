package expo.modules.octaveaudio

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Shader
import android.net.Uri
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL

/** La pochette du widget : lue une fois, réduite, gardée seule. Son adresse porte un jeton : elle ne s'écrit ni ne se journalise. */
internal object OctaveWidgetCover {
    private const val SIDE = 300
    private const val TIMEOUT_MS = 8_000

    /** Hors du fil principal. Rend la couleur moyenne ; `null` : pas de pochette, ou illisible. */
    fun fetch(context: Context, address: String): Int? = try {
        val bytes = open(address).use { it.readBytes() }
        val cover = square(bytes) ?: throw IllegalStateException()
        OctaveWidgetStore.coverFile(context).outputStream().use { cover.compress(Bitmap.CompressFormat.JPEG, 88, it) }
        average(cover)
    } catch (_: Exception) {
        null
    }

    private fun open(address: String): InputStream {
        if (!address.startsWith("http")) return java.io.File(requireNotNull(Uri.parse(address).path)).inputStream()
        val link = URL(address).openConnection() as HttpURLConnection
        link.connectTimeout = TIMEOUT_MS
        link.readTimeout = TIMEOUT_MS
        return link.inputStream
    }

    private fun square(bytes: ByteArray): Bitmap? {
        val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, size)
        val short = minOf(size.outWidth, size.outHeight)
        if (short <= 0) return null
        val options = BitmapFactory.Options().apply { inSampleSize = maxOf(1, Integer.highestOneBit(maxOf(1, short / SIDE))) }
        val image = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options) ?: return null
        val side = minOf(image.width, image.height)
        val cut = Bitmap.createBitmap(image, (image.width - side) / 2, (image.height - side) / 2, side, side)
        return Bitmap.createScaledBitmap(cut, SIDE, SIDE, true)
    }

    private fun average(cover: Bitmap): Int {
        val small = Bitmap.createScaledBitmap(cover, 12, 12, true)
        val pixels = IntArray(144).also { small.getPixels(it, 0, 12, 0, 0, 12, 12) }
        return Color.rgb(pixels.sumOf(Color::red) / 144, pixels.sumOf(Color::green) / 144, pixels.sumOf(Color::blue) / 144)
    }

    /** La pochette gardée, coins ronds : un widget ne sait pas les couper avant Android 12. */
    fun rounded(context: Context): Bitmap? {
        val cover = BitmapFactory.decodeFile(OctaveWidgetStore.coverFile(context).path) ?: return null
        val out = Bitmap.createBitmap(cover.width, cover.height, Bitmap.Config.ARGB_8888)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { shader = BitmapShader(cover, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP) }
        val radius = cover.width * 0.16f
        Canvas(out).drawRoundRect(0f, 0f, cover.width.toFloat(), cover.height.toFloat(), radius, radius, paint)
        return out
    }
}
