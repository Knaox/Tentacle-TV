// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
package expo.modules.mpvplayer

/** Un sous-titre externe à ajouter (`sub-add`) une fois le fichier chargé. */
data class MpvExternalSubtitle(val url: String, val select: Boolean)

/**
 * Ce que JS demande à `loadfile` : la source, ses en-têtes, la position de
 * départ et la sélection initiale des pistes. Même contrat que `MpvLoadConfig.swift`.
 *
 * Une séance du moteur désigne les pistes par leur identifiant mpv (`aid`, `sid` : le rang, à partir de 1), qu'elle
 * sait d'avance, et numérote chaque ouverture : tout évènement porte ce numéro, un écho de la précédente s'écarte.
 * L'écran local d'avant les désigne encore par `ff-index`.
 */
data class MpvLoadConfig(
    /** L'ouverture du moteur ; 0 : un écran qui ne les numérote pas. */
    val load: Int,
    val url: String,
    val headers: Map<String, String>?,
    val startPosition: Double?,
    val externalSubtitles: List<MpvExternalSubtitle>,
    val initialAudioFfIndex: Int?,
    val initialSubtitleFfIndex: Int?,
    val audioId: Int?,
    val subtitleId: Int?,
    /** Les secondes de film à charger avant de partir (`cache-pause-wait`). */
    val reserveSeconds: Double?,
    /** Le recul du démultiplexeur d'un saut exact (`hr-seek-demuxer-offset`). */
    val seekBackoffSeconds: Double?,
    /** Change pour forcer un rechargement de la MÊME URL (nouvel essai). */
    val reloadToken: String?,
) {
    /** Deux demandes qui désignent la même lecture : même ouverture, même URL, même jeton. */
    fun isSameMedia(other: MpvLoadConfig): Boolean =
        load == other.load && url == other.url && reloadToken == other.reloadToken

    companion object {
        /** Lit le dictionnaire de la prop `source`. `null` sans URL. */
        fun parse(source: Map<String, Any?>): MpvLoadConfig? {
            val url = source["url"] as? String ?: return null
            @Suppress("UNCHECKED_CAST")
            val externals = (source["externalSubtitles"] as? List<Map<String, Any?>>)?.mapNotNull { entry ->
                val subtitleUrl = entry["url"] as? String ?: return@mapNotNull null
                MpvExternalSubtitle(subtitleUrl, (entry["select"] as? Boolean) ?: false)
            } ?: emptyList()
            @Suppress("UNCHECKED_CAST")
            return MpvLoadConfig(
                load = (source["load"] as? Number)?.toInt() ?: 0,
                url = url,
                headers = source["headers"] as? Map<String, String>,
                startPosition = (source["startPosition"] as? Number)?.toDouble(),
                externalSubtitles = externals,
                initialAudioFfIndex = (source["initialAudioFfIndex"] as? Number)?.toInt(),
                initialSubtitleFfIndex = (source["initialSubtitleFfIndex"] as? Number)?.toInt(),
                audioId = (source["audioId"] as? Number)?.toInt(),
                subtitleId = (source["subtitleId"] as? Number)?.toInt(),
                reserveSeconds = (source["reserveSeconds"] as? Number)?.toDouble(),
                seekBackoffSeconds = (source["seekBackoffSeconds"] as? Number)?.toDouble(),
                reloadToken = source["reloadToken"] as? String,
            )
        }
    }
}
