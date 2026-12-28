package expo.modules.octaveaudio

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle

/**
 * Un geste du widget. Elle ne montre rien : si le son tient un titre, il obéit et l'écran d'accueil ne bouge pas ; sinon
 * (l'app a été fermée), elle ouvre l'app, qui reprend. Une activité et non une diffusion : Android interdit à une diffusion
 * d'ouvrir l'app, et le bouton n'aurait rien fait.
 */
class OctaveWidgetActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val heard = OctaveAudioEngine.fromWidget(intent.action)
        if (!heard) go(if (intent.action == OPEN) HOME else RESUME) else if (intent.action == OPEN) go(LISTENING)
        finish()
    }

    // ⚠️ Ces adresses traversent la chaîne (`src/octave/widget/widgetLink.ts`) : jamais renommées d'un seul côté.
    private fun go(link: String) = startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(link)).setPackage(packageName).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))

    internal companion object {
        const val OPEN = "expo.modules.octaveaudio.widget.OPEN"
        const val TOGGLE = "expo.modules.octaveaudio.widget.TOGGLE"
        const val NEXT = "expo.modules.octaveaudio.widget.NEXT"
        private const val HOME = "tentacle://octave"
        private const val LISTENING = "tentacle://listening"
        private const val RESUME = "tentacle://octave-resume"
    }
}
