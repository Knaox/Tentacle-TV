package expo.modules.offlinestorage

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import org.json.JSONObject

/**
 * LA notification des transferts : ce que le moteur dit d'un lot (`offline/live`), affiché tel quel. Le titre ou le
 * compte, l'état en toutes lettres (« Prêt dans 12 min », « En attente du Wi-Fi »), la barre, et un COMPTE À REBOURS
 * natif (chronomètre décroissant) qui avance seul. Suivi en direct coupé, le moteur n'y met que « 3 titres en
 * préparation · 42 % ».
 *
 * Elle vit sur le service de premier plan (`OfflineTransferService`), avec son bouton « Tout mettre en pause ». Service
 * arrêté (le lot attend le Wi-Fi, « Continuer en arrière-plan » coupé, ou Android le refuse), elle est posée SEULE,
 * sous un autre numéro que l'arrêt du service ne retire pas, et sans bouton : personne ne l'écouterait.
 */
object TransferNotice {
  const val SERVICE_ID = 4471
  private const val ALONE_ID = 4472
  private const val CHANNEL_ID = "offline_transfers"

  /** La carte du moteur (`OfflineFollowCard`). */
  class Card(json: JSONObject) {
    val title: String = json.optString("headline")
    val text: String = json.optString("status")
    val subText: String? = json.textOrNull("percentText")
    /** 0-100, ou négatif sans taille connue (barre indéterminée). */
    val percent: Int = json.optInt("percent", -1)
    /** Fin estimée (epoch ms) ; 0 : pas de compte à rebours. */
    val endsAtMs: Long = json.optLong("endsAtMs")
    val deepLink: String? = json.textOrNull("deepLink")
    val channel: String = json.optString("channel")
    val pauseLabel: String = json.optString("pauseLabel")

    /** `optString` rend le texte « null » d'un champ nul. */
    private fun JSONObject.textOrNull(key: String) = if (isNull(key)) null else optString(key)
  }

  @Volatile var card: Card? = null

  /** Android 13 demande la permission ; sans elle, il avale la notification sans rien dire. */
  fun allowed(context: Context): Boolean = NotificationManagerCompat.from(context).areNotificationsEnabled()

  /** Le service tourne : sa notification est la seule. */
  fun onService(context: Context) = post(context) { manager ->
    manager.notify(SERVICE_ID, build(context, withPause = true))
    manager.cancel(ALONE_ID)
  }

  /** Pas de service : la carte, seule — ou plus rien. */
  fun alone(context: Context) = post(context) { manager ->
    if (card != null) manager.notify(ALONE_ID, build(context, withPause = false)) else manager.cancel(ALONE_ID)
  }

  fun clearService(context: Context) = post(context) { it.cancel(SERVICE_ID) }

  private fun post(context: Context, act: (NotificationManagerCompat) -> Unit) {
    try {
      ensureChannel(context)
      act(NotificationManagerCompat.from(context))
    } catch (_: SecurityException) {
      // Permission refusée : le moteur l'apprend par `allowed`.
    }
  }

  fun ensureChannel(context: Context) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val name = card?.channel?.ifEmpty { null } ?: appName(context)
    val channel = NotificationChannel(CHANNEL_ID, name, NotificationManager.IMPORTANCE_LOW).apply {
      setSound(null, null)
      enableVibration(false)
      setShowBadge(false)
    }
    (context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager).createNotificationChannel(channel)
  }

  fun build(context: Context, withPause: Boolean): Notification {
    val shown = card
    val builder = NotificationCompat.Builder(context, CHANNEL_ID)
      .setSmallIcon(android.R.drawable.stat_notify_sync)
      .setContentTitle(shown?.title ?: appName(context))
      .setContentText(shown?.text)
      .setSubText(shown?.subText)
      .setOngoing(true)
      .setOnlyAlertOnce(true)
      .setSilent(true)
      .setPriority(NotificationCompat.PRIORITY_LOW)
      .setCategory(NotificationCompat.CATEGORY_PROGRESS)
      .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
      // Tant que la taille attendue n'est pas connue, la barre tourne sans mentir sur une avance qu'on ne sait pas
      // mesurer.
      .setProgress(100, (shown?.percent ?: 0).coerceIn(0, 100), (shown?.percent ?: -1) < 0)
      .setContentIntent(opening(context, shown?.deepLink))
    val endsAtMs = shown?.endsAtMs ?: 0
    if (endsAtMs > 0) {
      // Le chronomètre décroissant avance seul : rien à republier chaque seconde.
      builder.setWhen(endsAtMs).setShowWhen(true).setUsesChronometer(true).setChronometerCountDown(true)
    } else {
      builder.setShowWhen(false).setUsesChronometer(false)
    }
    val pauseLabel = shown?.pauseLabel.orEmpty()
    if (withPause && pauseLabel.isNotEmpty()) {
      val pause = Intent(OfflineTransferService.ACTION_PAUSE).setPackage(context.packageName)
      builder.addAction(android.R.drawable.ic_media_pause, pauseLabel, PendingIntent.getBroadcast(context, 1, pause, FLAGS))
    }
    return builder.build()
  }

  private const val FLAGS = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT

  /** Où mène un toucher : l'écran des transferts, sinon l'app. */
  private fun opening(context: Context, link: String?): PendingIntent? {
    val intent = if (link != null) {
      Intent(Intent.ACTION_VIEW, Uri.parse(link)).setPackage(context.packageName)
    } else {
      context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return null
    }
    return PendingIntent.getActivity(context, if (link != null) 2 else 0, intent, FLAGS)
  }

  private fun appName(context: Context): String = context.applicationInfo.loadLabel(context.packageManager).toString()
}
