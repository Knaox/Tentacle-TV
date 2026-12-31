package com.tentacletv.startup

import com.facebook.react.ReactPackage
import com.facebook.react.ViewManagerOnDemandReactPackage
import com.facebook.react.bridge.NativeModule
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.uimanager.ViewManager

/**
 * Les vues natives des bibliothèques, déclarées À LA DEMANDE. Au démarrage,
 * React Native décrivait d'un bloc au JavaScript les propriétés, commandes et
 * évènements de TOUTES les vues de l'app — la trentaine de formes SVG, la
 * WebView, le lecteur vidéo — avant la première image. Avec
 * `getLazyViewManagersEnabled` (`MainApplication`), chacune ne se décrit qu'à
 * son premier usage ; il y faut des paquets qui savent les nommer une à une, ce
 * que la plupart des bibliothèques ne font pas. Celui-ci le fait pour elles.
 *
 * Il n'apporte aucun module : les paquets d'origine restent dans la liste.
 */
class LazyViewsPackage(packages: List<ReactPackage>) : ReactPackage, ViewManagerOnDemandReactPackage {
  private val packages = packages.filter { it !is ViewManagerOnDemandReactPackage }

  private var managers: Map<String, ViewManager<*, *>>? = null

  /** Un nom présent deux fois : le dernier paquet l'emporte, comme sans la paresse. */
  @Synchronized
  private fun managers(context: ReactApplicationContext): Map<String, ViewManager<*, *>> =
    managers ?: packages.flatMap { it.createViewManagers(context) }.associateBy { it.name }.also { managers = it }

  override fun getViewManagerNames(reactContext: ReactApplicationContext): Collection<String> = managers(reactContext).keys

  override fun createViewManager(reactContext: ReactApplicationContext, viewManagerName: String): ViewManager<*, *>? =
    managers(reactContext)[viewManagerName]

  override fun createNativeModules(reactContext: ReactApplicationContext): List<NativeModule> = emptyList()

  override fun createViewManagers(reactContext: ReactApplicationContext): List<ViewManager<*, *>> = emptyList()
}
