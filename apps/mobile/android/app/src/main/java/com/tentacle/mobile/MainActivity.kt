package com.tentacle.mobile
import expo.modules.splashscreen.SplashScreenManager

import android.content.res.Configuration
import android.content.Intent
import android.os.Build
import android.os.Bundle

import com.facebook.react.ReactActivity
import com.facebook.react.ReactActivityDelegate
import com.facebook.react.defaults.DefaultNewArchitectureEntryPoint.fabricEnabled
import com.facebook.react.defaults.DefaultReactActivityDelegate
import com.facebook.react.uimanager.DisplayMetricsHolder

import expo.modules.ReactActivityDelegateWrapper
import expo.modules.systembars.NavigationBar

class MainActivity : ReactActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    // Partage système vers Tentacle TV (withShareToTentacle) : avant que React Native ne lise l'intent.
    ShareIntake.rewrite(intent, contentResolver)
    // Set the theme to AppTheme BEFORE onCreate to support
    // coloring the background, status bar, and navigation bar.
    // This is required for expo-splash-screen.
    // setTheme(R.style.AppTheme);
    // @generated begin expo-splashscreen - expo prebuild (DO NOT MODIFY) sync-f3ff59a738c56c9a6119210cb55f0b613eb8b6af
    SplashScreenManager.registerOnActivity(this)
    // @generated end expo-splashscreen
    super.onCreate(null)
    // React Native vient de poser, derrière les boutons du système, une bande opaque aux couleurs du thème du téléphone.
    // L'app démarre sur son encre : boutons blancs, sans bande ; l'app dit ensuite leur couleur (`modules/system-bars`).
    NavigationBar.show(window, darkButtons = false)
    // Le thème le dit déjà (`android:forceDarkAllowed`, styles.xml) ; certaines surcouches
    // (ColorOS) forcent le sombre sans le lire : la vue racine refuse aussi, pour tout l'arbre.
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      window.decorView.isForceDarkAllowed = false
    }
  }

  /**
   * React Native lit la taille de l'écran à la première mise en page qui suit une rotation. Clavier ouvert, elle passe AVANT
   * que la nouvelle taille soit connue, et il ne la relit plus : l'app gardait la disposition d'avant (le champ du chat sous
   * le clavier), un tour en retard à chaque fois. On la relit donc quand le système dit que tout a changé.
   */
  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    window.decorView.post {
      DisplayMetricsHolder.initDisplayMetrics(applicationContext)
      // Une mise en page de plus : c'est là que React Native compare la taille à celle qu'il a dite au JavaScript.
      window.decorView.requestLayout()
    }
  }

  // Partage système vers Tentacle TV (withShareToTentacle) : l'app déjà ouverte reçoit le lien par `url`.
  override fun onNewIntent(intent: Intent) {
    ShareIntake.rewrite(intent, contentResolver)
    super.onNewIntent(intent)
  }

  /**
   * Returns the name of the main component registered from JavaScript. This is used to schedule
   * rendering of the component.
   */
  override fun getMainComponentName(): String = "main"

  /**
   * Returns the instance of the [ReactActivityDelegate]. We use [DefaultReactActivityDelegate]
   * which allows you to enable New Architecture with a single boolean flags [fabricEnabled]
   */
  override fun createReactActivityDelegate(): ReactActivityDelegate {
    return ReactActivityDelegateWrapper(
          this,
          BuildConfig.IS_NEW_ARCHITECTURE_ENABLED,
          object : DefaultReactActivityDelegate(
              this,
              mainComponentName,
              fabricEnabled
          ){})
  }

  /**
    * Align the back button behavior with Android S
    * where moving root activities to background instead of finishing activities.
    * @see <a href="https://developer.android.com/reference/android/app/Activity#onBackPressed()">onBackPressed</a>
    */
  override fun invokeDefaultOnBackPressed() {
      if (Build.VERSION.SDK_INT <= Build.VERSION_CODES.R) {
          if (!moveTaskToBack(false)) {
              // For non-root activities, use the default implementation to finish them.
              super.invokeDefaultOnBackPressed()
          }
          return
      }

      // Use the default back button implementation on Android S
      // because it's doing more than [Activity.moveTaskToBack] in fact.
      super.invokeDefaultOnBackPressed()
  }
}
