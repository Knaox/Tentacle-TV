package expo.modules.octaveaudio

import expo.modules.kotlin.Promise
import expo.modules.kotlin.exception.Exceptions
import expo.modules.kotlin.functions.Queues
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

/**
 * Le module Expo « OctaveAudio » : ce que la PAGE a encore à demander au son. Presque rien : la musique est menée par le
 * moteur Tentacle, en natif ([EngineLink]). La page allume le lien, dessine la position et la vague ; ses gestes vont au
 * moteur, jamais ici. Le jumeau d'iOS est `OctaveAudioModule.swift`.
 */
class OctaveAudioModule : Module() {
    override fun definition() = ModuleDefinition {
        Name("OctaveAudio")

        Events("onPosition")

        OnCreate {
            OctaveAudioEngine.showPositionTo(this@OctaveAudioModule) { position -> sendEvent("onPosition", position) }
        }

        OnDestroy { OctaveAudioEngine.showPositionTo(this@OctaveAudioModule, null) }

        // Application derrière : l'état se dit moins souvent (`StatePace`). Fil principal (cycle de vie de l'hôte).
        OnActivityEntersBackground { OctaveAudioEngine.setInBackground(true) }

        OnActivityEntersForeground { OctaveAudioEngine.setInBackground(false) }

        // Le premier usage d'Octave : le moteur Tentacle et le son se parlent désormais tout seuls.
        AsyncFunction("attach") { promise: Promise ->
            EngineLink.attach(appContext.reactContext ?: throw Exceptions.ReactContextLost()) { promise.resolve(null) }
        }

        // Le niveau de la platine qu'on entend (`LevelMeter`) ; `null` : rien de mesuré.
        AsyncFunction("level") { OctaveAudioEngine.level() }.runOnQueue(Queues.MAIN)

        // Le widget : la clé du titre qu'il montre (la page y reprend), et tout effacer quand le compte change ou s'en va.
        AsyncFunction("widgetLastKey") { appContext.reactContext?.let { OctaveWidgetStore.read(it)?.key } }.runOnQueue(Queues.MAIN)
        AsyncFunction("widgetClear") { appContext.reactContext?.let(OctaveWidget::clear) }.runOnQueue(Queues.MAIN)
    }
}
