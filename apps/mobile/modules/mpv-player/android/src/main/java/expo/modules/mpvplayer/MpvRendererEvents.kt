// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/android/src/main/java/expo/modules/mpvplayer/MPVLayerRenderer.kt,
// révision 4faddc5f du 2026-09-12), publié sous Mozilla Public License 2.0. Ce
// fichier reste couvert par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ;
// adaptation Tentacle TV : sélection initiale par identifiant, tampon unifié.
package expo.modules.mpvplayer

import android.util.Log

/**
 * Les rappels de libmpv (thread de libmpv-android) : propriétés observées et
 * événements. Chaque remontée au délégué passe par le thread principal.
 */
internal object MpvRendererEvents {
    fun onFileLoaded(renderer: MpvRenderer) {
        val handle = renderer.mpv ?: return
        val stream = renderer.pendingStream
        stream?.audio?.let { handle.setPropertyInt("aid", it) }
        val beside = stream?.subtitleFile
        val inside = stream?.subtitle
        when {
            beside != null -> {
                handle.command(arrayOf("sub-add", beside, "select"))
                renderer.applyBidiMode(handle, handle.getPropertyInt("sid") ?: -1)
            }
            inside != null -> {
                handle.setPropertyInt("sid", inside)
                renderer.applyBidiMode(handle, inside)
            }
            else -> handle.setPropertyString("sid", "no")
        }
        renderer.fileLoaded = true
        renderer.isSeeking = false
        renderer.applyPause()
        renderer.updateLoading(false)

        val tracks = renderer.trackList(handle)
        val video = tracks.firstOrNull { it["type"] == "video" && it["selected"] == true } ?: tracks.firstOrNull { it["type"] == "video" }
        val duration = handle.getPropertyDouble("duration") ?: 0.0
        val width = video?.get("width") as? Int ?: 0
        val height = video?.get("height") as? Int ?: 0
        renderer.notify { it.rendererDidLoad(duration, width, height, tracks) }
    }

    fun onLong(renderer: MpvRenderer, property: String, value: Long) {
        if (property != "track-list/count") return
        if (!renderer.fileLoaded) return
        val handle = renderer.mpv ?: return
        val tracks = renderer.trackList(handle)
        renderer.notify { it.rendererDidUpdateTracks(tracks) }
    }

    fun onBoolean(renderer: MpvRenderer, property: String, value: Boolean) {
        when (property) {
            "pause" -> {
                renderer.observedPause()
            }
            "paused-for-cache" -> {
                renderer.pausedForCache = value
                renderer.reportBuffering()
            }
            "eof-reached" -> if (value && renderer.fileLoaded) {
                notifyPosition(renderer)
                renderer.notify { it.rendererDidEnd() }
            }
        }
    }

    fun onString(renderer: MpvRenderer, property: String, value: String) {
        if (property != "video-params/gamma") return
        if (!renderer.fileLoaded) return
        val handle = renderer.mpv ?: return
        val width = handle.getPropertyInt("video-params/w") ?: 0
        val height = handle.getPropertyInt("video-params/h") ?: 0
        renderer.notify { it.rendererDidUpdatePicture(width, height) }
    }

    fun onDouble(renderer: MpvRenderer, property: String, value: Double) {
        when (property) {
            "duration" -> {
                renderer.cachedDuration = value
                notifyPosition(renderer)
            }
            "time-pos" -> {
                renderer.cachedPosition = value
                if (renderer.isSeeking) notifyPosition(renderer) else tellProgressWhenDue(renderer)
            }
            "demuxer-cache-duration" -> {
                renderer.cachedCacheSeconds = value
                // Le film n'avance pas encore : seule sa réserve dit ce que le lien porte.
                if (renderer.isLoading || renderer.pausedForCache) tellProgressWhenDue(renderer)
            }
        }
    }

    /** Deux fois par seconde au plus, pas à chaque image. */
    private fun tellProgressWhenDue(renderer: MpvRenderer) {
        val now = System.currentTimeMillis()
        if (now - renderer.lastProgressUpdateTime < 500) return
        renderer.lastProgressUpdateTime = now
        notifyPosition(renderer)
    }

    private fun notifyPosition(renderer: MpvRenderer) {
        val position = renderer.cachedPosition
        val duration = renderer.cachedDuration
        val cache = renderer.cachedCacheSeconds
        // `cache-speed` : des octets par seconde.
        val inputBps = (renderer.mpv?.getPropertyDouble("cache-speed") ?: 0.0) * 8
        renderer.notify { it.rendererDidProgress(position, duration, cache, inputBps) }
    }

    fun onEvent(renderer: MpvRenderer, eventId: Int) {
        when (eventId) {
            MPVLib.MPV_EVENT_START_FILE -> renderer.startedCurrentLoad = true
            MPVLib.MPV_EVENT_FILE_LOADED -> onFileLoaded(renderer)
            MPVLib.MPV_EVENT_SEEK -> {
                renderer.isSeeking = true
                renderer.updateLoading(true)
            }
            MPVLib.MPV_EVENT_PLAYBACK_RESTART -> {
                renderer.isSeeking = false
                renderer.updateLoading(false)
                val position = renderer.mpv?.getPropertyDouble("time-pos") ?: renderer.cachedPosition
                renderer.notify { it.rendererDidRestart(position) }
            }
            MPVLib.MPV_EVENT_END_FILE -> onEndFile(renderer)
            MPVLib.MPV_EVENT_SHUTDOWN -> Log.w(MpvRenderer.TAG, "mpv arrêté")
        }
    }

    /**
     * libmpv-android ne transmet pas la raison d'END_FILE ; on la déduit. Avant
     * le START_FILE de la demande en cours, c'est l'ancien fichier, arrêté par
     * `loadfile … replace` ou `stop` — rien à dire (le prendre pour un échec
     * faisait relancer chaque rechargement en transcodage). Après, une fin
     * sans `eof-reached` est un échec, à l'ouverture comme en cours de lecture.
     */
    private fun onEndFile(renderer: MpvRenderer) {
        if (!renderer.startedCurrentLoad) return
        renderer.startedCurrentLoad = false
        val eof = renderer.mpv?.getPropertyBoolean("eof-reached") ?: false
        if (eof) return
        renderer.fileLoaded = false
        renderer.updateLoading(false)
        val message = renderer.lastError
        Log.e(MpvRenderer.TAG, "échec de lecture : ${message ?: "sans raison donnée"}")
        renderer.notify { it.rendererDidFail(born = true, message = message) }
    }
}
