package expo.modules.octaveaudio

/**
 * Le RYTHME des états rapportés au moteur Tentacle (lot « bat », 08/11). L'horloge
 * (`PlaybackCore.tick`) ne tourne déjà qu'en lecture ; application derrière, elle garde sa précision
 * (fondus, signal de départ) mais la position part plus rarement, au rythme donné par le moteur — un changement d'état
 * (`queueState`) part toujours aussitôt, et le retour au premier plan envoie l'état tout de suite. La
 * notification et l'écran verrouillé lisent la position dans la session média : ils n'en dépendent pas. Le JavaScript, lui,
 * ne reçoit rien derrière.
 * Fil principal seulement.
 */
internal object StatePace {
    /** L'activité de l'application est en pause (derrière, écran éteint) : posé par le module. */
    var inBackground = false

    fun everyMs(): Long = if (inBackground) EngineLimits.stateBehindEveryMs else EngineLimits.stateEveryMs
}
