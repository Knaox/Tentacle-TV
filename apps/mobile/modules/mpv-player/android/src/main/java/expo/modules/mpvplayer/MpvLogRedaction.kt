// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
package expo.modules.mpvplayer

/**
 * Ce qu'une ligne de mpv ne doit pas emporter dans le journal du téléphone ni
 * dans les détails d'un échec : l'adresse d'un film (elle porte le jeton de la
 * session) et tout jeton cité à part, par exemple dans une adresse relative de
 * HLS ou un en-tête. Le reste de la ligne dit encore ce qui a échoué.
 */
internal object MpvLogRedaction {
    private val address = Regex("""\b([a-zA-Z][a-zA-Z0-9+.-]*://)[^\s'"]+""")
    private val authorization = Regex("""(?i)\b(authorization\s*[:=]).*""")
    private val secret = Regex("""(?i)((?:api_?key|token)\s*[=:]\s*)("[^"]*"|[^\s&'",]+)""")

    fun redact(line: String): String =
        listOf(address, authorization, secret).fold(line) { text, pattern -> pattern.replace(text, "$1…") }
}
