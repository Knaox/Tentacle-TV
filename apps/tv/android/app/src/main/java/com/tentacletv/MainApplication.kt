package com.tentacletv

import android.app.Application
import android.content.Context
import android.content.res.Configuration
import com.facebook.react.PackageList
import com.facebook.react.ReactApplication
import com.facebook.react.ReactInstanceManager
import com.facebook.react.ReactNativeHost
import com.facebook.react.ReactPackage
import com.facebook.react.config.ReactFeatureFlags
import com.facebook.react.defaults.DefaultReactNativeHost
import com.facebook.react.shell.MainPackageConfig
import com.facebook.react.soloader.OpenSourceMergedSoMapping
import com.facebook.soloader.SoLoader
import com.swmansion.rnscreens.ScreenStack
import com.tentacletv.boot.BootSoundPackage
import com.tentacletv.core.TentacleEnginePackage
import com.tentacletv.device.DevicePackage
import com.tentacletv.device.DeviceSignals
import com.tentacletv.device.RenderTierStore
import com.tentacletv.exoplayer.ExoPackage
import com.tentacletv.focus.TentacleFocusPackage
import com.tentacletv.media.MediaCapabilitiesPackage
import com.tentacletv.memory.LiteMemory
import com.tentacletv.mpv.MpvPackage
import com.tentacletv.network.TvHttpClients
import com.tentacletv.opening.OpeningPackage
import com.tentacletv.probe.PlayerProbePackage
import com.tentacletv.render.ImagePipelineTuning
import com.tentacletv.render.RenderPackage

class MainApplication : Application(), ReactApplication {

  /** Densité normalisée (cf. TvDensity) posée AUSSI sur le contexte APPLICATION :
   *  React Native calcule `Dimensions` depuis celui-ci (DisplayMetricsHolder) —
   *  sans ça, seule la partie native serait à l'échelle, pas l'UI JS. */
  override fun attachBaseContext(base: Context) {
    val cfg = Configuration()
    cfg.densityDpi = TvDensity.densityDpi(base)
    super.attachBaseContext(base.createConfigurationContext(cfg))
  }

  override val reactNativeHost: ReactNativeHost =
      object : DefaultReactNativeHost(this) {
        override fun getPackages(): List<ReactPackage> {
            // Fresco réglé pour la TV (`render/ImagePipelineTuning` : textures envoyées d'avance).
            val images = TvHttpClients.forImages { ImagePipelineTuning.config(this@MainApplication) }
            return PackageList(this@MainApplication, MainPackageConfig(images)).packages + listOf(VoiceRecognitionPackage(), MpvPackage(), ExoPackage(), TentacleFocusPackage(), PlayerProbePackage(), RenderPackage(), MediaCapabilitiesPackage(), DevicePackage(), BootSoundPackage(), OpeningPackage(), TentacleEnginePackage())
        }

        // Le canal du serveur s'ouvre dès l'accueil : prêt avant lui (`network/QuietSockets`).
        override fun createReactInstanceManager(): ReactInstanceManager =
            super.createReactInstanceManager().also { it.addReactInstanceEventListener(TvHttpClients) }

        override fun getJSMainModuleName(): String = "index"

        override fun getUseDeveloperSupport(): Boolean = BuildConfig.DEBUG

        override val isNewArchEnabled: Boolean = false
        override val isHermesEnabled: Boolean = true
      }

  override fun onCreate() {
    super.onCreate()
    // Les signaux du niveau de rendu (mémoire, cœurs, SoC), lus sur un fil à
    // part dès maintenant : prêts avant que le JS ne les demande, donc avant
    // la première image (`device/DeviceSignals`).
    DeviceSignals.prime(this)
    // Les requêtes n'éveillent plus les WebView pour leurs cookies (`network/TvHttpClients`).
    TvHttpClients.install(this)
    SoLoader.init(this, OpenSourceMergedSoMapping)
    // Émet AUSSI les événements TV key-DOWN (eventKeyAction=0) et leurs
    // répétitions vers useTVEventHandler — sans ce flag, seuls les key-up
    // (a=1) remontent au JS et un MAINTIEN (avance rapide) est indiscernable
    // d'appuis répétés (cf. useButtonSeek / react-native-tvos discussion #728).
    ReactFeatureFlags.enableKeyDownEvents = true
    // Un écran recouvert (l'accueil sous une fiche, sous le lecteur) reste
    // attaché, invisible, son focus bloqué (patch de react-native-screens,
    // `CoveredScreens`) : le retrait puis la réattache figeaient le fil
    // d'interface 150 à 170 ms à chaque Retour sur la Shield.
    ScreenStack.keepCoveredScreensAttached = true
    // Le fondu de page de l'Apple TV (`IosFade`, même patch) : 320 ms d'UIKit,
    // l'écran qui part s'efface par-dessus l'autre — plus de creux sombre.
    ScreenStack.fadeLikeIos = true
    // Le budget mémoire du mode Lite (`memory/LiteMemory`), parti de la
    // décision du lancement précédent ; le JS le confirme avant la première
    // image (`TentacleDevice.report`). En Lite, les images des écrans
    // recouverts sont relâchées (`ScreenStack.releaseCoveredScreens`).
    LiteMemory.apply(RenderTierStore(this).lastTier)
  }

  /** Lite : le système manque de mémoire, ou l'app passe derrière — les images
   *  que rien n'affiche quittent la mémoire. Normal : rien de plus qu'avant. */
  override fun onTrimMemory(level: Int) {
    super.onTrimMemory(level)
    LiteMemory.onTrimMemory(level)
  }
}
