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
import android.os.Handler
import android.os.Looper
import androidx.core.content.ContextCompat
import com.tentacletv.core.TentacleOtherMedia

/**
 * Le son d'un film auprès du système : le focus audio, et la sortie débranchée. Une coupure (une autre app, un appel, un
 * casque retiré) fait taire le film tout de suite ([quiet]), puis le FAIT est dit au moteur Tentacle ([tell], `SoundFact`) :
 * c'est lui qui décide si le film reprendra (`core/…/sound/`, la même règle que la musique et que l'iPhone). Un simple
 * « baisse le son » (une notification) passe par-dessus sans rien changer. Fil principal.
 */
internal class FilmSound(
    context: Context,
    private val quiet: () -> Unit,
    private val tell: (fact: String, fields: Map<String, Any?>) -> Unit,
) : AudioManager.OnAudioFocusChangeListener {
    private val appContext = context.applicationContext
    private val audioManager = appContext.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private var hasFocus = false
    private var listens = false
    private val otherMedia = TentacleOtherMedia(audioManager, Handler(Looper.getMainLooper())) { tell("otherMedia", emptyMap()) }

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
            if (intent?.action != AudioManager.ACTION_AUDIO_BECOMING_NOISY) return
            quiet()
            tell("outputLost", emptyMap())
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
        otherMedia.stop()
        if (!hasFocus) hasFocus = audioManager.requestAudioFocus(request) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
    }

    /** Le film est fermé. */
    fun release() {
        if (listens) appContext.unregisterReceiver(unplugged)
        listens = false
        otherMedia.stop()
        audioManager.abandonAudioFocusRequest(request)
        hasFocus = false
    }

    override fun onAudioFocusChange(change: Int) {
        when (change) {
            AudioManager.AUDIOFOCUS_GAIN -> {
                hasFocus = true
                otherMedia.stop()
                tell("back", mapOf("mayResume" to true))
            }
            AudioManager.AUDIOFOCUS_LOSS, AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> {
                hasFocus = false
                quiet()
                val forGood = change == AudioManager.AUDIOFOCUS_LOSS
                tell("cut", mapOf("forGood" to forGood))
                // Android n'annonce pas autrement qu'une autre app joue pendant ce temps.
                if (!forGood) otherMedia.watch()
            }
        }
    }
}
