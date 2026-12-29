package expo.modules.offlinestorage

import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMuxer
import java.io.File
import java.nio.ByteBuffer

/**
 * Remux SANS ré-encodage d'un MP4 fragmenté en MP4 classique.
 *
 * Le mode Allégé est le transcodage progressif de Jellyfin (`frag_keyframe +
 * empty_moov`) : un fichier valide, mais sans index ni durée. mpv s'en
 * accommode ; ExoPlayer y voit une durée inconnue et un flux qu'on ne peut
 * pas parcourir — plus de progression, pas de reprise, sous-titres calés sur
 * une horloge figée. On récrit les échantillons tels quels dans un MP4 doté de
 * sa table (`MediaExtractor` → `MediaMuxer`), à côté : le moteur juge ce qui est
 * écrit et remplace l'original (`engine/light_index.rs`).
 *
 * `MediaMuxer` REFUSE certains formats audio dans un MP4 : son `addTrack` lève.
 * Jusqu'ici l'exception emportait toute la finalisation, qui se retentait
 * indéfiniment sur un fichier qu'aucune reprise n'arrangerait. On la distingue
 * désormais : la piste refusée rend `NO_AUDIO`, et le moteur le dit. Écrire le
 * fichier sans elle serait pire — un titre muet présenté comme prêt.
 */
object Mp4Finalizer {
  private const val BUFFER_BYTES = 8 shl 20

  /** Les verdicts, mot pour mot ceux du module iOS. */
  private const val OK = "ok"
  private const val FAILED = "failed"
  private const val NO_AUDIO = "noaudio"

  fun remux(source: File, target: File): String {
    if (!source.isFile) return FAILED
    val extractor = MediaExtractor()
    var muxer: MediaMuxer? = null
    var started = false
    try {
      extractor.setDataSource(source.absolutePath)
      val out = MediaMuxer(target.absolutePath, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
      muxer = out
      val trackMap = IntArray(extractor.trackCount) { -1 }
      var sourceAudio = 0
      var muxedAudio = 0
      for (index in 0 until extractor.trackCount) {
        val format = extractor.getTrackFormat(index)
        val mime = format.getString(MediaFormat.KEY_MIME) ?: continue
        // Vidéo et audio seulement : les sous-titres vivent en side-cars.
        if (!mime.startsWith("video/") && !mime.startsWith("audio/")) continue
        val isAudio = mime.startsWith("audio/")
        if (isAudio) sourceAudio++
        val muxed = try {
          out.addTrack(format)
        } catch (error: Exception) {
          // Une piste audio que le conteneur refuse : on le saura après la
          // boucle. Tout autre refus reste une panne ordinaire.
          if (!isAudio) throw error
          continue
        }
        trackMap[index] = muxed
        if (isAudio) muxedAudio++
        extractor.selectTrack(index)
      }
      if (trackMap.none { it >= 0 }) return FAILED
      if (sourceAudio > 0 && muxedAudio == 0) return NO_AUDIO
      out.start()
      started = true
      val buffer = ByteBuffer.allocateDirect(BUFFER_BYTES)
      val info = MediaCodec.BufferInfo()
      while (true) {
        val size = extractor.readSampleData(buffer, 0)
        if (size < 0) break
        val track = trackMap[extractor.sampleTrackIndex]
        if (track >= 0) {
          info.set(0, size, extractor.sampleTime, sampleFlags(extractor.sampleFlags))
          out.writeSampleData(track, buffer, info)
        }
        extractor.advance()
      }
      out.stop()
      started = false
      out.release()
      muxer = null
      extractor.release()
      return OK
    } catch (_: Exception) {
      return FAILED
    } finally {
      try { if (started) muxer?.stop() } catch (_: Exception) { }
      try { muxer?.release() } catch (_: Exception) { }
      try { extractor.release() } catch (_: Exception) { }
    }
  }

  private fun sampleFlags(flags: Int): Int =
    if (flags and MediaExtractor.SAMPLE_FLAG_SYNC != 0) MediaCodec.BUFFER_FLAG_KEY_FRAME else 0
}
