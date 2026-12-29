package expo.modules.offlinestorage

import android.content.Context
import expo.modules.kotlin.exception.Exceptions
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

/**
 * Sur Android, l'exclusion de la sauvegarde est déclarative : les règles
 * `res/xml/offline_backup_rules.xml` et `offline_data_extraction_rules.xml`
 * écartent le dossier `files/offline`. Le module n'a donc rien à faire ici ;
 * il existe pour que le JavaScript ait la même surface sur les deux
 * plateformes.
 *
 * Il démarre l'écoute native du moteur (`OfflineHost`) — les transferts, leur service de premier plan, leur notification
 * et la finalisation des fichiers Allégé s'y passent sans le JavaScript. Le moteur et son écoute vivent pour le
 * processus : un rechargement du JavaScript ne coupe aucun transfert.
 */
class OfflineStorageModule : Module() {
  private val context: Context
    get() = appContext.reactContext ?: throw Exceptions.ReactContextLost()

  override fun definition() = ModuleDefinition {
    Name("OfflineStorage")

    // L'écoute native du moteur. À appeler une fois le moteur démarré, avant qu'il ouvre la base des titres gardés.
    Function("startOfflineHost") {
      OfflineHost.start(context)
      true
    }

    Function("setExcludedFromBackup") { _: String, _: Boolean -> false }
  }
}
