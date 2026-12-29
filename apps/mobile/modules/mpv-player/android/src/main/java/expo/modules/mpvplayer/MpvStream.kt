// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
package expo.modules.mpvplayer

import org.json.JSONObject

/**
 * Un flux à ouvrir, tel que le moteur Tentacle le donne (`PlayerNativeStream`) ; même lecture que `MpvStream.swift`. Les
 * pistes sont désignées par leur identifiant mpv (`aid`, `sid`), chaque ouverture porte un numéro : tout ce que mpv en dit
 * le porte aussi.
 */
class MpvStream(stream: JSONObject) {
    val load = stream.optInt("load")
    /** Une adresse, ou le chemin d'un titre gardé. ⚠️ Elle porte le jeton : jamais journalisée. */
    val url: String = stream.optString("url")
    val start = stream.optDouble("startSeconds", 0.0)
    val paused = stream.optBoolean("paused")
    val rate = stream.optDouble("rate", 1.0)
    val audio = stream.number("audio")?.toInt()
    val subtitle = stream.number("subtitle")?.toInt()
    /** Un sous-titre à part, à ajouter et à montrer. */
    val subtitleFile: String? = stream.optJSONObject("subtitleFile")?.optString("url")
    /** Les secondes de film à charger avant de partir (`cache-pause-wait`). */
    val reserve = stream.number("reserveSeconds")
    /** Le recul du démultiplexeur d'un saut exact (`hr-seek-demuxer-offset`). */
    val seekBackoff = stream.number("seekBackoffSeconds")
    /** Les options d'un cœur de mpv, posées avant qu'il naisse. */
    val options: List<Pair<String, String>> = stream.optJSONArray("options")?.let { list ->
        (0 until list.length()).map { list.getJSONObject(it) }.map { it.getString("name") to it.getString("value") }
    }.orEmpty()
}

/** Un nombre, ou `null` s'il manque ou vaut `null`. */
internal fun JSONObject.number(name: String): Double? = if (isNull(name)) null else optDouble(name)
