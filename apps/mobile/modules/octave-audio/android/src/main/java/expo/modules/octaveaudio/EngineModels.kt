package expo.modules.octaveaudio

import org.json.JSONObject

// Ce que le moteur envoie d'un titre (`OctaveEngineCommand`), et ce qu'on lui rapporte (`OctaveEngineEvent`), champ pour
// champ. org.json seulement. ⚠️ Ces noms traversent la porte : ils ne se renomment jamais.

/** Ce que le système affiche (`source.meta`, écrit par le moteur) ; `artworkUrl` : prête à lire, ou un fichier gardé. */
internal data class TrackMeta(val title: String, val artist: String?, val album: String?, val artworkUrl: String?)

/**
 * D'où se lit un titre : le fichier gardé sur l'appareil d'abord, sinon l'adresse. `direct` : un flux résolu par ce
 * téléphone, jugé par le moteur, ouvert SANS en-tête ; `fallbackUrl` dit alors de quel serveur il vient (`SourcePolicy`). `headers` : pour l'adresse du
 * serveur seulement (celle-ci, ou le repli).
 */
internal data class AudioSource(
    val url: String,
    val origin: String,
    val durationMs: Long?,
    /** Le gain linéaire du titre (ReplayGain), calculé par le moteur. */
    val gain: Double,
    val headers: Map<String, String>,
    val direct: Boolean = false,
    val fallbackUrl: String? = null,
) {
    companion object {
        fun of(o: JSONObject?): AudioSource? {
            if (o == null) return null
            val kept = o.optJSONObject("kept")?.stringOrNull("localUri")?.takeIf { it.isNotEmpty() }
            val url = kept ?: o.stringOrNull("url") ?: return null
            val headers = mutableMapOf<String, String>()
            if (kept == null) o.optJSONArray("headers")?.let { pairs ->
                for (i in 0 until pairs.length()) pairs.optJSONArray(i)?.takeIf { it.length() == 2 }?.let { headers[it.getString(0)] = it.getString(1) }
            }
            return AudioSource(
                url, o.stringOrNull("origin") ?: "library", o.longOrNull("durationMs"), o.doubleOrNull("gain") ?: 1.0, headers,
                direct = kept == null && o.stringOrNull("open") == "direct",
                fallbackUrl = o.stringOrNull("fallbackUrl"),
            )
        }
    }
}

/** Ce que dit un rapport d'état (`OctaveEngineState`). */
internal data class DeckState(
    val status: String,
    val trackKey: String?,
    val positionMs: Long,
    val durationMs: Long?,
    val volume: Double,
    val muted: Boolean,
)

internal object EngineReports {
    fun state(s: DeckState): JSONObject = JSONObject().put("type", "state").put(
        "state",
        JSONObject()
            .put("status", s.status)
            .put("trackKey", s.trackKey.orNull())
            .put("positionMs", s.positionMs)
            .put("durationMs", s.durationMs ?: JSONObject.NULL)
            .put("volume", s.volume)
            .put("muted", s.muted),
    )

    fun advanced(fromKey: String?, toKey: String?): JSONObject =
        JSONObject().put("type", "advanced").put("fromKey", fromKey.orNull()).put("toKey", toKey.orNull())

    /**
     * Le même, après une FIN : où le titre d'avant s'est tu, et sa durée. Un flux rompu finit lui aussi, et le moteur le
     * reprendra (`octave/player/recovery.rs`).
     */
    fun advancedAtEnd(from: DeckEntry?, fromMs: Long?, toKey: String?): JSONObject = advanced(from?.trackKey, toKey).apply {
        if (fromMs != null) put("fromMs", fromMs).put("fromDurationMs", from?.lengthMs() ?: JSONObject.NULL)
    }

    /** Le suivant préparé ne s'ouvre pas : le moteur lui cherche une autre source (`swapSource`). */
    fun needSource(trackKey: String): JSONObject = JSONObject().put("type", "needSource").put("trackKey", trackKey)

    /** La barre du système : c'est le moteur qui dit où aller, et dans quel titre. */
    fun seekTo(positionMs: Long): JSONObject = JSONObject().put("type", "seekTo").put("positionMs", positionMs)

    /** Ce que le système fait au son (`SoundFact`, `core/…/sound/`). Le moteur décide s'il reprendra. */
    fun sound(fact: String, forGood: Boolean = false, mayResume: Boolean = false): JSONObject =
        JSONObject().put("type", "sound").put("heard", JSONObject().put("fact", fact).put("forGood", forGood).put("mayResume", mayResume))

    fun swapped(trackKey: String, origin: String): JSONObject =
        JSONObject().put("type", "swapped").put("trackKey", trackKey).put("origin", origin)

    fun remote(command: String): JSONObject = JSONObject().put("type", "remote").put("command", command)

    /** L'application est fermée pour de bon : le moteur, qui survit avec le processus, oublie aussi. */
    fun appClosed(): JSONObject = JSONObject().put("type", "appClosed")

    // `put(clé, null)` RETIRE la clé : un champ nul du contrat s'écrit `JSONObject.NULL`.
    private fun String?.orNull(): Any = this ?: JSONObject.NULL
}

// `optString` rend « null » (la chaîne) pour un JSON nul : on lit la nullité d'abord.
internal fun JSONObject.stringOrNull(key: String): String? = if (!has(key) || isNull(key)) null else optString(key)

internal fun JSONObject.doubleOrNull(key: String): Double? =
    if (!has(key) || isNull(key)) null else optDouble(key).takeIf { it.isFinite() }

internal fun JSONObject.longOrNull(key: String): Long? = doubleOrNull(key)?.toLong()
