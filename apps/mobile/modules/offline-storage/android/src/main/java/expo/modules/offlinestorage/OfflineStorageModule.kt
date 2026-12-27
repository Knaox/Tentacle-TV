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
 * Il démarre l'écoute native du moteur (`OfflineHost`) — les transferts, leur service de premier plan et la
 * finalisation des fichiers Allégé s'y passent sans le JavaScript — et porte ce que l'app montre
 * elle-même : le suivi en direct (`LiveTransferNotice`).
 */
class OfflineStorageModule : Module() {
  private val context: Context
    get() = appContext.reactContext ?: throw Exceptions.ReactContextLost()

  override fun definition() = ModuleDefinition {
    Name("OfflineStorage")

    // L'écoute native du moteur, avec les mots de la notification dans la langue de l'app. À appeler une fois
    // le moteur démarré, et de nouveau quand la langue change.
    Function("startOfflineHost") { words: Map<String, String> ->
      val word = { key: String -> words[key] ?: "" }
      OfflineHost.start(
        context,
        OfflineHost.Words(word("channel"), word("title"), word("one"), word("many"), word("progress"), word("pauseAll")),
      )
      true
    }

    Function("setExcludedFromBackup") { _: String, _: Boolean -> false }

    // Les minuteurs du JavaScript vivants application derrière : la musique d'Octave (`JsKeepAlive`).
    Function("holdJsAlive") {
      JsKeepAlive.hold(context)
    }

    Function("releaseJsAlive") {
      JsKeepAlive.release(context)
      true
    }

    // Le suivi en direct (`LiveTransferNotice`) : le JavaScript donne les mots,
    // la barre et la fin estimée ; le chronomètre natif décompte seul.
    Function("showLiveTransfer") {
        channelName: String, title: String, text: String, subText: String?, progress: Int, endsAtMs: Double, deepLink: String? ->
      LiveTransferNotice.show(
        context,
        channelName,
        LiveTransferNotice.Content(title, text, subText, progress, endsAtMs.toLong(), deepLink),
      )
    }

    Function("hideLiveTransfer") {
      LiveTransferNotice.hide(context)
    }

    // `MediaMuxer` écrit déjà l'entrée d'échantillon HEVC sous `hvc1`, et
    // ExoPlayer lit les deux formes : la réparation que réclame iOS n'a rien
    // à faire ici. Même surface, sans effet.
    AsyncFunction("promoteHevcTag") { _: String ->
      false
    }

    // Le moteur et son écoute vivent pour le processus : un rechargement du JavaScript ne coupe aucun transfert.
    OnDestroy {
      appContext.reactContext?.let {
        LiveTransferNotice.hide(it)
        JsKeepAlive.release(it)
      }
    }
  }
}
