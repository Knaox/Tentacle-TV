// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
package expo.modules.mpvplayer

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import androidx.core.content.ContextCompat

/**
 * Le son d'un film auprès du système : le focus audio, et la sortie débranchée. Ce qui le coupe arrive par [onCut], sur le
 * fil principal : une autre app ou un appel, un casque retiré (le film ne passe jamais de lui-même au haut-parleur). Un
 * simple « baisse le son » (une notification) passe par-dessus sans rien changer.
 */
internal class FilmSound(context: Context, private val onCut: () -> Unit) : AudioManager.OnAudioFocusChangeListener {
    private val appContext = context.applicationContext
    private val audioManager = appContext.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private var hasFocus = false
    private var listens = false

    /**
     * UNE requête pour toute la vie de la vue. En refaire une à chaque reprise
     * faisait perdre le focus à la précédente : Android annonçait la perte à
     * l'instant même où l'on relançait, et la lecture se remettait en pause
     * (mesuré à l'émulateur, après un appel entrant).
     */
    private val request: AudioFocusRequest by lazy {
        val attributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_MOVIE)
            .build()
        AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(attributes)
            .setOnAudioFocusChangeListener(this)
            .build()
    }

    /** Casque débranché, Bluetooth coupé : le système le dit avant de rendre le son au haut-parleur. */
    private val unplugged = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            if (intent?.action == AudioManager.ACTION_AUDIO_BECOMING_NOISY) onCut()
        }
    }

    /** Avant de jouer. */
    fun take() {
        if (!listens) {
            // Une diffusion du système : reçue même par un récepteur que personne d'autre ne peut appeler.
            val noisy = IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY)
            ContextCompat.registerReceiver(appContext, unplugged, noisy, ContextCompat.RECEIVER_NOT_EXPORTED)
            listens = true
        }
        if (!hasFocus) hasFocus = audioManager.requestAudioFocus(request) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
    }

    /** Le film est fermé. */
    fun release() {
        if (listens) appContext.unregisterReceiver(unplugged)
        listens = false
        audioManager.abandonAudioFocusRequest(request)
        hasFocus = false
    }

    override fun onAudioFocusChange(change: Int) {
        if (change != AudioManager.AUDIOFOCUS_LOSS && change != AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) return
        hasFocus = false
        onCut()
    }
}
