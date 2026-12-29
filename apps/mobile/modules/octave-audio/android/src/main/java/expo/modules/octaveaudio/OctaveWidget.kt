package expo.modules.octaveaudio

import android.content.Context
import android.os.Handler
import android.os.Looper
import com.tentacletv.core.TentacleCore
import org.json.JSONObject
import java.util.concurrent.Executors

/**
 * Le widget mini-lecteur, nourri par le MOTEUR (`octave.widget`, `core/…/octave/listening/widget.rs`), en natif : l'app
 * derrière, sa page dort, et le titre change quand même. Écouté dès le lancement : un compte qui s'en va efface l'écran
 * d'accueil même si la musique n'a pas été ouverte. Sans widget posé, aucune image ne se lit. Le jumeau d'iOS est
 * `OctaveWidgetLink.swift`. Fil principal, sauf la lecture d'une pochette.
 */
internal object OctaveWidget {
    /** Le début du message : les autres nouvelles d'Octave, qui portent un titre entier, ne sont pas décodées pour rien. */
    private const val NEWS = "{\"domain\":\"octave\",\"type\":\"widget\","

    private val main = Handler(Looper.getMainLooper())
    private val reader by lazy { Executors.newSingleThreadExecutor() }
    private var subscription: AutoCloseable? = null

    /** L'adresse de la pochette du titre en cours, en mémoire seulement. */
    private var coverOf: Pair<String, String>? = null

    fun listen(context: Context) {
        val application = context.applicationContext
        main.post {
            if (subscription != null) return@post
            subscription = TentacleCore.addListener("octave") { json ->
                if (!json.startsWith(NEWS)) return@addListener
                val news = JSONObject(json).optJSONObject("news") ?: return@addListener
                main.post { hear(application, news) }
            }
        }
    }

    /** Les playlists (`playlists`) ne vont qu'au widget de l'iPhone : Android n'a que le mini-lecteur. */
    private fun hear(context: Context, news: JSONObject) {
        when (news.stringOrNull("say")) {
            "now" -> news.optJSONObject("now")?.let { show(context, it) }
            "stopped" -> rest(context)
            "clear" -> clear(context)
        }
    }

    private fun show(context: Context, now: JSONObject) {
        val key = now.stringOrNull("key") ?: return
        val same = OctaveWidgetStore.read(context)?.takeIf { it.key == key }
        coverOf = now.stringOrNull("cover")?.let { key to it }
        OctaveWidgetStore.write(
            context,
            WidgetNow(key, now.stringOrNull("title") ?: "", now.stringOrNull("artist"), now.optBoolean("playing"), now.optBoolean("hasNext"), same?.tint),
        )
        if (same == null) OctaveWidgetStore.coverFile(context).delete()
        if (!OctaveWidgetProvider.isPlaced(context)) return
        OctaveWidgetProvider.draw(context)
        if (same?.tint == null) readCover(context)
    }

    /** La musique est quittée : le dernier titre reste, prêt à être repris. */
    fun rest(context: Context) {
        val now = OctaveWidgetStore.read(context) ?: return
        if (now.playing) OctaveWidgetStore.write(context, now.copy(playing = false))
        OctaveWidgetProvider.draw(context)
    }

    private fun clear(context: Context) {
        coverOf = null
        OctaveWidgetStore.clear(context)
        OctaveWidgetProvider.draw(context)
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
