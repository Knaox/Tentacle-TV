package expo.modules.octaveaudio

import org.json.JSONObject

/**
 * Ce que le SYSTÈME fait au moteur — focus audio (appel, alarme, autre
 * application, canard), sortie débranchée, et les commandes de la session média
 * (notification, écran verrouillé, casque, montre) — et ce que le moteur Tentacle en
 * apprend (`remote`, `sound`). Lecture / pause : appliquées ici tout de suite (réactivité), puis
 * transmises — c'est lui qui tient l'intention « lecture ». Une coupure du son : en pause tout de
 * suite, et c'est lui qui dit si l'on reprend. Précédent, suivant, position : transmis seulement.
 */
internal class RemoteControls(private val core: PlaybackCore) : AudioFocusKeeper.Sink, SessionCommandSink {
    private fun send(command: String) = core.host.report(EngineReports.remote(command))

    override fun onCut(forGood: Boolean): Boolean {
        val played = quiet()
        sound(EngineReports.sound("cut", forGood = forGood))
        return played
    }

    override fun onOtherMedia() = sound(EngineReports.sound("otherMedia"))

    override fun onBack() = sound(EngineReports.sound("back", mayResume = true))

    override fun onDuck(ducked: Boolean) = core.setDucked(ducked)

    override fun onBecomingNoisy() {
        quiet()
        sound(EngineReports.sound("outputLost"))
    }

    /** Le son se tait tout de suite ; vrai si l'on jouait. */
    private fun quiet(): Boolean {
        if (!core.isPlaying()) return false
        core.pauseDecks()
        core.queueState()
        return true
    }

    private fun sound(fact: JSONObject) = core.host.report(fact)

    override fun onSessionPlay() {
        // Rien de chargé, un titre fini ou en erreur : le moteur sait d'où repartir.
        if (!core.canResume()) return send("play")
        if (core.resume()) send("play")
    }

    override fun onSessionPause() {
        core.pause()
        send("pause")
    }

    override fun onSessionSeek(positionMs: Long) = core.host.report(EngineReports.seekTo(positionMs))

    override fun onSessionSkip(forward: Boolean) = send(if (forward) "next" else "previous")
}
