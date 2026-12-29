// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/android/src/main/java/expo/modules/mpvplayer/MpvPlayerModule.kt,
// révision 4faddc5f du 2026-09-12), publié sous Mozilla Public License 2.0. Ce
// fichier reste couvert par la MPL-2.0 (https://mozilla.org/MPL/2.0/).
package expo.modules.mpvplayer

import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.functions.Queues
import expo.modules.kotlin.modules.ModuleDefinition

/**
 * Le module Expo « MpvPlayer » sur Android : mêmes noms qu'iOS. Ce que mpv joue n'y passe pas : le moteur Tentacle le mène
 * en natif (`MpvPlayerView`).
 */
class MpvPlayerModule : Module() {
    override fun definition() = ModuleDefinition {
        Name("MpvPlayer")

        // Sans AirPlay sur Android : jamais actif.
        Function("isAirPlayRouteActive") { false }
        // AV1 : dav1d en logiciel, ou MediaCodec quand la puce le décode — mpv choisit (`hwdec-codecs`).
        Function("supportsAv1HardwareDecode") { false }

        // Le mode d'affichage de la fenêtre, pour les deux moteurs (cf. DisplayModeBridge).
        Function("getDisplayModes") { DisplayModeBridge.snapshot(appContext.currentActivity) }
        AsyncFunction("setPreferredDisplayMode") { modeId: Int ->
            DisplayModeBridge.apply(appContext.currentActivity, modeId)
        }.runOnQueue(Queues.MAIN)

        // La batterie (même contrat qu'iOS) : `level` de 0 à 1, -1 inconnu.
        Function("batteryStatus") { batteryStatus(appContext.reactContext) }

        View(MpvPlayerView::class) {
            Events("onPicture")

            // La séance de lecture que cette vue joue (`openSession` du moteur Tentacle).
            Prop("session") { view: MpvPlayerView, session: Int -> view.play(session) }
            // Les sous-titres suivent les commandes posées sur l'image : c'est l'écran qui sait où elles sont.
            Prop("subtitleScale") { view: MpvPlayerView, scale: Double -> view.setSubtitles(scale = if (scale > 0) scale else 1.0) }
            Prop("subtitlePosition") { view: MpvPlayerView, position: Int -> view.setSubtitles(position = position.coerceIn(0, 150)) }
            Prop("frameRate") { view: MpvPlayerView, fps: Double -> view.setContentFrameRate(fps) }

            AsyncFunction("release") { view: MpvPlayerView -> view.release() }

            // Le démontage se fait ici, à la destruction par React Native — pas
            // à `onDetachedFromWindow`, qu'un rattachement sans destruction
            // (transition d'écran) rendrait définitif.
            OnViewDestroys { view: MpvPlayerView -> view.release() }
        }
    }
}
