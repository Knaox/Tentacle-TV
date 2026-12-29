package expo.modules.octaveaudio

import org.json.JSONObject

/**
 * Le rythme des états, la réserve et la patience du réseau : donnés par le moteur en s'attachant (`configure`,
 * `core/…/octave/player/phone_limits.rs`), les mêmes que sur l'iPhone. Posés avant qu'une platine existe. Fil principal
 * seulement.
 */
internal object EngineLimits {
    var stateEveryMs = 0L
        private set
    var stateBehindEveryMs = 0L
        private set

    /** La réserve se remplit jusqu'à la borne haute, puis plus rien ne part jusqu'à la basse. */
    var aheadLowMs = 0
        private set
    var aheadHighMs = 0
        private set
    var aheadBytes = 0
        private set
    var networkTimeoutMs = 0
        private set

    fun read(command: JSONObject) {
        stateEveryMs = command.longOrNull("stateEveryMs") ?: 0
        stateBehindEveryMs = command.longOrNull("stateBehindEveryMs") ?: 0
        aheadLowMs = command.optInt("aheadLowMs")
        aheadHighMs = command.optInt("aheadHighMs")
        aheadBytes = command.optInt("aheadBytes")
        networkTimeoutMs = command.optInt("networkTimeoutMs")
    }
}
