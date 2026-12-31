// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/android/src/main/java/expo/modules/mpvplayer/MPVLayerRenderer.kt,
// révision 4faddc5f du 2026-09-12), publié sous Mozilla Public License 2.0. Ce
// fichier reste couvert par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ;
// adaptation Tentacle TV : une seule énumération.
package expo.modules.mpvplayer

import org.json.JSONException
import org.json.JSONObject

/** Toutes les pistes telles que mpv les voit ; le moteur Tentacle les relie à celles de Jellyfin. */
internal fun MpvRenderer.trackList(handle: MPVLib): List<Map<String, Any>> {
    val tracks = mutableListOf<Map<String, Any>>()
    val count = handle.getPropertyInt("track-list/count") ?: 0
    for (index in 0 until count) {
        val prefix = "track-list/$index/"
        val type = handle.getPropertyString(prefix + "type") ?: continue
        val id = handle.getPropertyInt(prefix + "id") ?: continue
        val track = mutableMapOf<String, Any>("id" to id, "type" to type)
        val external = handle.getPropertyBoolean(prefix + "external") ?: false
        track["external"] = external
        if (external) handle.getPropertyString(prefix + "external-filename")?.let { track["externalFilename"] = it }
        handle.getPropertyString(prefix + "title")?.let { track["title"] = it }
        handle.getPropertyString(prefix + "lang")?.let { track["lang"] = it }
        handle.getPropertyString(prefix + "codec")?.let { track["codec"] = it }
        if (type == "video") {
            handle.getPropertyInt(prefix + "demux-w")?.let { track["width"] = it }
            handle.getPropertyInt(prefix + "demux-h")?.let { track["height"] = it }
        }
        track["selected"] = handle.getPropertyBoolean(prefix + "selected") ?: false
        track["default"] = handle.getPropertyBoolean(prefix + "default") ?: false
        track["forced"] = handle.getPropertyBoolean(prefix + "forced") ?: false
        tracks.add(track)
    }
    return tracks
}

private fun MpvRenderer.subtitleCodec(handle: MPVLib, trackId: Int): String? {
    val count = handle.getPropertyInt("track-list/count") ?: 0
    for (index in 0 until count) {
        val prefix = "track-list/$index/"
        if (handle.getPropertyString(prefix + "type") != "sub") continue
        if (handle.getPropertyInt(prefix + "id") != trackId) continue
        return handle.getPropertyString(prefix + "codec")
    }
    return null
}

/** Un ASS aux scripts droite-à-gauche a besoin d'`Encoding=-1` ; rien d'autre de son style n'est touché. */
internal fun MpvRenderer.applyBidiMode(handle: MPVLib, trackId: Int) {
    val codec = if (trackId >= 0) subtitleCodec(handle, trackId) else null
    val isAss = codec == "ass" || codec == "ssa"
    handle.setPropertyString("sub-ass-style-overrides", if (isAss) "Encoding=-1" else "")
}

fun MpvRenderer.setAudioTrack(id: Int) {
    mpv?.setPropertyInt("aid", id)
}

/** `null` : sous-titres coupés. */
fun MpvRenderer.setSubtitleTrack(id: Int?) {
    val handle = mpv ?: return
    if (id == null) handle.setPropertyString("sid", "no") else handle.setPropertyInt("sid", id)
    applyBidiMode(handle, id ?: -1)
}

/** Ajoute un sous-titre à part et le montre ; la liste des pistes se remonte d'elle-même (`track-list/count`). */
fun MpvRenderer.addSubtitle(url: String) {
    val handle = mpv ?: return
    handle.command(arrayOf("sub-add", url, "select"))
    applyBidiMode(handle, handle.getPropertyInt("sid") ?: -1)
}

/**
 * Le flux s'est-il perdu sans erreur ? La réserve (`demuxer-cache-state`) le dit : `ended`, elle a atteint la fin du
 * flux ; `untilSeconds`, jusqu'où elle va. Vide : rien à lire.
 */
fun MpvRenderer.checkStream(): Map<String, Any> {
    val raw = mpv?.getPropertyString("demuxer-cache-state") ?: return emptyMap()
    val state = try { JSONObject(raw) } catch (e: JSONException) { return emptyMap() }
    val told = mutableMapOf<String, Any>()
    if (state.has("eof")) told["ended"] = state.optBoolean("eof")
    if (state.has("cache-end")) told["untilSeconds"] = state.optDouble("cache-end")
    return told
}
