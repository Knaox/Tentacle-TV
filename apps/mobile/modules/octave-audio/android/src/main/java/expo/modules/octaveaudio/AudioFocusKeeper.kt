package expo.modules.octaveaudio

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Build
import android.os.Handler
import android.util.Log

/**
 * Le focus audio, tenu À LA MAIN pour les deux platines (jamais par ExoPlayer :
 * deux lecteurs se le disputeraient), et la sortie débranchée.
 *
 * - Une perte, passagère ou définitive : pause tout de suite, et le fait est dit au moteur
 *   (`sound`) — qui coupe, qui reprend, c'est lui qui en décide (`core/…/sound/`), la même règle
 *   que sur l'iPhone et que pour un film. Ce qui sonne pendant ce temps lui est dit aussi
 *   (`OtherMedia`) : Android n'annonce pas autrement qu'une autre app joue.
 * - Canard (« baisser le son », navigation GPS) : volume × 0,2 le temps de
 *   l'interruption. `setWillPauseWhenDucked(true)` : sans lui, Android 8+ baisse
 *   le son lui-même et ne prévient pas — c'est le moteur qui l'applique.
 * - `ACTION_AUDIO_BECOMING_NOISY` (casque débranché, Bluetooth coupé) : pause
 *   immédiate, et le fait est dit. Écouté tant que le focus est tenu.
 *
 * Fil principal (rappels sur `handler`).
 */
internal class AudioFocusKeeper(context: Context, private val handler: Handler, private val sink: Sink) {
    interface Sink {
        /** Le focus est perdu : mettre en pause. Vrai si l'on jouait. */
        fun onCut(forGood: Boolean): Boolean

        /** Pendant la coupure, une autre app joue un son de média. */
        fun onOtherMedia()

        /** Le focus revient. */
        fun onBack()

        fun onDuck(ducked: Boolean)

        fun onBecomingNoisy()
    }

    private val appContext = context.applicationContext
    private val audioManager = appContext.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private var held = false
    private val otherMedia = OtherMedia(audioManager, handler, sink::onOtherMedia)
    private var noisyRegistered = false

    private val focusListener = AudioManager.OnAudioFocusChangeListener { change -> onFocusChange(change) }

    private val request: AudioFocusRequest = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
        .setAudioAttributes(
            AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                .build(),
        )
        .setWillPauseWhenDucked(true)
        .setOnAudioFocusChangeListener(focusListener, handler)
        .build()

    private val noisyReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            if (intent?.action == AudioManager.ACTION_AUDIO_BECOMING_NOISY) sink.onBecomingNoisy()
        }
    }

    /** Demande le focus avant de jouer. Faux : refusé (un appel en cours) — ne pas jouer. */
    fun acquire(): Boolean {
        otherMedia.stop()
        if (!held) {
            val result = audioManager.requestAudioFocus(request)
            held = result == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
            if (!held) {
                Log.w(TAG, "focus audio refusé ($result)")
                return false
            }
        }
        registerNoisy()
        return true
    }

    /** Rien ne jouera plus (arrêt, fin de la file) : le focus est rendu. */
    fun release() {
        otherMedia.stop()
        unregisterNoisy()
        if (held) {
            audioManager.abandonAudioFocusRequest(request)
            held = false
        }
        sink.onDuck(false)
    }

    private fun onFocusChange(change: Int) {
        when (change) {
            AudioManager.AUDIOFOCUS_GAIN -> {
                held = true
                sink.onDuck(false)
                otherMedia.stop()
                sink.onBack()
            }
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> sink.onDuck(true)
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> {
                if (sink.onCut(forGood = false)) otherMedia.watch()
            }
            AudioManager.AUDIOFOCUS_LOSS -> {
                // Perdu pour de bon : aucun retour à attendre, le focus est rendu.
                sink.onCut(forGood = true)
                release()
            }
        }
    }

    private fun registerNoisy() {
        if (noisyRegistered) return
        val filter = IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY)
        // Diffusion du système : reçue même par un récepteur non exporté.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            appContext.registerReceiver(noisyReceiver, filter, Context.RECEIVER_NOT_EXPORTED)
        } else {
            appContext.registerReceiver(noisyReceiver, filter)
        }
        noisyRegistered = true
    }

    private fun unregisterNoisy() {
        if (!noisyRegistered) return
        noisyRegistered = false
        try {
            appContext.unregisterReceiver(noisyReceiver)
        } catch (error: IllegalArgumentException) {
            Log.w(TAG, "récepteur « sortie débranchée » déjà retiré", error)
        }
    }

    private companion object {
        const val TAG = "OctaveAudio"
    }
}
