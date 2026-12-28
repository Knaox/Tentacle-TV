package expo.modules.octaveaudio

import android.content.Context
import android.os.Handler
import android.os.Looper
import java.util.concurrent.Executors

/**
 * Le widget mini-lecteur, nourri par le SON, en natif : l'app derrière, sa page dort, et le titre change quand même. Rien ne
 * s'écrit au fil de la position, seulement quand le titre, l'état ou le suivant change ; sans widget posé, aucune image ne se lit.
 * Fil principal, sauf la lecture d'une pochette.
 */
internal object OctaveWidget {
    /** Un enchaînement passe par plusieurs états : un seul dessin, une fois posé. */
    private const val SETTLE_MS = 350L

    private val main = Handler(Looper.getMainLooper())
    private val reader by lazy { Executors.newSingleThreadExecutor() }

    private var shown: WidgetNow? = null
    private var waiting: Runnable? = null
    /** L'adresse de la pochette du titre en cours, en mémoire seulement. */
    private var coverOf: Pair<String, String>? = null

    /** Ce que joue la platine devant ; appelé à chaque état, ne fait rien tant que rien ne change. */
    fun tell(context: Context, entry: DeckEntry, playing: Boolean, hasNext: Boolean) {
        val meta = entry.meta ?: return
        val next = WidgetNow(entry.trackKey, meta.title, meta.artist, playing, hasNext)
        if (next == shown) return
        shown = next
        coverOf = meta.artworkUrl?.let { entry.trackKey to it }
        waiting?.let(main::removeCallbacks)
        waiting = Runnable { settle(context) }.also { main.postDelayed(it, SETTLE_MS) }
    }

    /** La musique est quittée : le dernier titre reste, prêt à être repris. */
    fun rest(context: Context) {
        waiting?.let(main::removeCallbacks)
        shown = null
        val now = OctaveWidgetStore.read(context) ?: return
        if (now.playing) OctaveWidgetStore.write(context, now.copy(playing = false))
        OctaveWidgetProvider.draw(context)
    }

    fun clear(context: Context) {
        waiting?.let(main::removeCallbacks)
        shown = null
        coverOf = null
        OctaveWidgetStore.clear(context)
        OctaveWidgetProvider.draw(context)
    }

    private fun settle(context: Context) {
        val now = shown ?: return
        val before = OctaveWidgetStore.read(context)
        val same = before?.takeIf { it.key == now.key }
        OctaveWidgetStore.write(context, now.copy(tint = same?.tint))
        if (same == null) OctaveWidgetStore.coverFile(context).delete()
        if (!OctaveWidgetProvider.isPlaced(context)) return
        OctaveWidgetProvider.draw(context)
        if (same?.tint == null) readCover(context)
    }

    /** Un titre sans pochette (ou un widget qu'on vient de poser) : on la lit, une fois. */
    fun readCover(context: Context) {
        val (key, address) = coverOf ?: return
        reader.execute {
            val tint = OctaveWidgetCover.fetch(context, address) ?: return@execute
            main.post {
                val now = OctaveWidgetStore.read(context)
                if (now?.key != key) return@post OctaveWidgetStore.coverFile(context).delete().let {}
                OctaveWidgetStore.write(context, now.copy(tint = tint))
                OctaveWidgetProvider.draw(context)
            }
        }
    }
}
