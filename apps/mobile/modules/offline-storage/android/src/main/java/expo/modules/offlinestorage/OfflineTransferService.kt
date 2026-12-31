package expo.modules.offlinestorage

import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat

/**
 * Le service de premier plan qui tient l'application vivante pendant un transfert hors ligne : sans lui, écran éteint
 * ou application derrière, Android suspend le processus et le flux avec lui. Il ne vit QUE le temps que le moteur le
 * demande (`held.keepsApp`, suivi par `OfflineHost`), avec une notification discrète (canal à importance basse, sans
 * son) que le moteur écrit (`TransferNotice`).
 *
 * Android 15 limite le type `dataSync` à six heures par jour : à l'échéance, `onTimeout` arrête le service proprement —
 * le transfert continue en processus tant que l'application vit.
 *
 * Écran verrouillé, son bouton « Pause » est le seul endroit où l'on peut arrêter un transfert. L'appui va au moteur, à
 * qui appartient la file : le service ne décide de rien tout seul.
 */
class OfflineTransferService : Service() {
  companion object {
    /** L'action du bouton « Pause » de la notification, relayée au moteur. */
    const val ACTION_PAUSE = "expo.modules.offlinestorage.PAUSE_TRANSFERS"

    @Volatile var running = false
      private set
    /** Ce que `OfflineHost` branche pour recevoir l'appui sur « Pause ». */
    @Volatile var onPauseRequested: (() -> Unit)? = null

    /** Démarre le service ; `false` si Android refuse (depuis l'arrière-plan, quota). */
    fun start(context: Context): Boolean = try {
      ContextCompat.startForegroundService(context, Intent(context, OfflineTransferService::class.java))
      true
    } catch (_: Exception) {
      false
    }

    fun stop(context: Context) {
      runCatching { context.stopService(Intent(context, OfflineTransferService::class.java)) }
    }
  }

  /** L'appui sur « Pause » : le service ne fait que le relayer. */
  private val pauseReceiver = object : BroadcastReceiver() {
    override fun onReceive(context: Context?, intent: Intent?) {
      if (intent?.action == ACTION_PAUSE) onPauseRequested?.invoke()
    }
  }
  private var receiverRegistered = false

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    try {
      TransferNotice.ensureChannel(this)
      if (!receiverRegistered) {
        ContextCompat.registerReceiver(this, pauseReceiver, IntentFilter(ACTION_PAUSE), ContextCompat.RECEIVER_NOT_EXPORTED)
        receiverRegistered = true
      }
      val type = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC else 0
      running = true
      ServiceCompat.startForeground(this, TransferNotice.SERVICE_ID, TransferNotice.build(this, withPause = true), type)
      // Le suivi passe sur la notification du service : plus de doublon.
      TransferNotice.onService(this)
    } catch (_: Exception) {
      running = false
      stopSelf()
    }
    // Relancé dans un processus neuf, sans moteur, le service ne servirait à rien.
    return START_NOT_STICKY
  }

  /** Android 15 : le quota `dataSync` est épuisé — on s'efface proprement. */
  override fun onTimeout(startId: Int, fgsType: Int) {
    running = false
    ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
    stopSelf()
    TransferNotice.alone(this)
  }

  /**
   * L'application balayée des récentes : le service RESTE. C'est lui qui garde le processus — moteur et flux compris —
   * et l'arrêter ici tuait le transfert en cours (« quitter l'app pendant la préparation, tout s'arrête », alpha
   * mobile, 21/10). Il s'arrête quand le moteur se libère.
   */
  override fun onTaskRemoved(rootIntent: Intent?) {
    super.onTaskRemoved(rootIntent)
  }

  override fun onDestroy() {
    running = false
    if (receiverRegistered) {
      runCatching { unregisterReceiver(pauseReceiver) }
      receiverRegistered = false
    }
    super.onDestroy()
  }
}
