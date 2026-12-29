package expo.modules.octaveaudio

import android.net.Uri
import androidx.annotation.OptIn
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.util.UnstableApi
import java.util.concurrent.atomic.AtomicLong

/**
 * Un titre posé sur une platine : ce que le moteur en a dit (titre, source) et le
 * `MediaItem` qui le joue. L'entrée voyage DANS le `MediaItem` (son `tag`) :
 * la platine sait toujours quel titre elle joue, même après un enchaînement.
 * La source peut changer (`swapSource`) : on refait alors un `MediaItem`.
 */
internal class DeckEntry(val trackKey: String, private val durationMs: Long?, val meta: TrackMeta?, var source: AudioSource) {
    /** La durée annoncée par la bibliothèque, faute de celle du décodeur. */
    fun knownDurationMs(): Long? = durationMs ?: source.durationMs

    /** La durée que le décodeur a dite pendant l'écoute (posée par l'horloge) ; à défaut, l'annoncée. */
    var heardDurationMs: Long? = null

    fun lengthMs(): Long? = heardDurationMs ?: knownDurationMs()

    fun gain(): Float = source.gain.toFloat()

    @OptIn(UnstableApi::class)
    fun mediaItem(): MediaItem {
        val metadata = MediaMetadata.Builder()
            .setTitle(meta?.title)
            .setArtist(meta?.artist)
            .setAlbumTitle(meta?.album)
            .setArtworkUri(meta?.artworkUrl?.let(Uri::parse))
            .setDurationMs(knownDurationMs())
            .setMediaType(MediaMetadata.MEDIA_TYPE_MUSIC)
            .setIsPlayable(true)
            .setIsBrowsable(false)
            .build()
        return MediaItem.Builder()
            // Un identifiant NEUF par `MediaItem` : le même titre peut se suivre lui-même (répétition).
            .setMediaId("octave-${SEQUENCE.incrementAndGet()}")
            .setUri(source.url)
            .setMediaMetadata(metadata)
            .setTag(this)
            .build()
    }

    private companion object {
        val SEQUENCE = AtomicLong()
    }
}

/** L'entrée que porte un `MediaItem` posé par ce moteur (`null` pour tout autre). */
internal val MediaItem.entry: DeckEntry? get() = localConfiguration?.tag as? DeckEntry
