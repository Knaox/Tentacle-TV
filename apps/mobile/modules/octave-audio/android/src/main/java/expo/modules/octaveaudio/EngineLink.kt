package expo.modules.octaveaudio

import android.content.Context
import android.os.Handler
import android.os.Looper
import com.tentacletv.core.TentacleCore
import org.json.JSONObject

/**
 * Le LIEN avec le moteur Tentacle (`core/`, domaine `octave`) : ses ordres arrivent ici, ce que fait le son lui est
 * rapporté — en natif, que le JavaScript soit gelé ou non (Android fige ses minuteurs dès que l'app passe derrière). La
 * file, le titre suivant, la source, la durée du fondu : tout est décidé là-bas ; ce module n'exécute que ce qu'il reçoit
 * (README du module). Le jumeau d'iOS est `EngineLink.swift`.
 */
internal object EngineLink {
    /**
     * Le début d'un ordre. Le domaine puis le type ouvrent toujours le message (essai du moteur, `tests/door.rs`) : les
     * autres nouvelles d'Octave, qui portent un titre entier, ne sont pas décodées pour rien.
     */
    private const val ORDER = "{\"domain\":\"octave\",\"type\":\"engine\","

    private val main = Handler(Looper.getMainLooper())

    /** Une écoute par processus, prise au premier usage d'Octave, jamais rendue : elle ne coûte rien au repos. */
    private var subscription: AutoCloseable? = null

    /**
     * S'attache au moteur (sans effet si c'est fait) : il apprend que la musique est de TOUTE l'app — c'est lui qui en
     * tire ce qui la met en pause et ce qui l'arrête — et qu'il doit donner des sources prêtes à lire.
     * `done` : le moteur le sait, un geste peut partir.
     */
    fun attach(context: Context, done: () -> Unit) {
        val application = context.applicationContext
        main.post {
            if (subscription != null) return@post done()
            subscription = TentacleCore.addListener("octave") { json ->
                if (!json.startsWith(ORDER)) return@addListener
                val command = JSONObject(json).optJSONObject("command") ?: return@addListener
                // Le fil du moteur : on rend la main tout de suite, et les ordres restent dans leur ordre.
                main.post { OctaveAudioEngine.obey(application, command) }
            }
            report(JSONObject().put("type", "attach").put("absoluteSources", true).put("scope", "app"), done)
        }
    }

    /** Une nouvelle du son. */
    fun report(event: JSONObject, done: () -> Unit = {}) {
        val intent = JSONObject().put("domain", "octave").put("type", "playerNews").put("event", event)
        TentacleCore.dispatch(intent.toString()) { done() }
    }
}
