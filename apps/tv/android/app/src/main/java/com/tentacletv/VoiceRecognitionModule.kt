package com.tentacletv

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.util.Log
import com.facebook.react.bridge.*
import com.facebook.react.bridge.UiThreadUtil
import com.facebook.react.modules.core.DeviceEventManagerModule

class VoiceRecognitionModule(reactContext: ReactApplicationContext) :
    ReactContextBaseJavaModule(reactContext), ActivityEventListener {

    private var speechRecognizer: SpeechRecognizer? = null
    private val mainHandler = Handler(Looper.getMainLooper())

    companion object {
        private const val VOICE_REQUEST_CODE = 9999
        private const val TAG = "VoiceRecognition"
    }

    init {
        reactContext.addActivityEventListener(this)
    }

    override fun getName(): String = "VoiceRecognition"

    /**
     * Comment cet appareil écoute : `inline`, le service de reconnaissance, l'app
     * reste à l'écran et tient le micro ; `intent`, l'écran de dictée du système
     * (certains boîtiers n'ont que lui) ; rien, il ne sait pas : l'app ne promet rien.
     */
    @ReactMethod
    fun mode(promise: Promise) {
        promise.resolve(
            when {
                SpeechRecognizer.isRecognitionAvailable(reactApplicationContext) -> "inline"
                Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).resolveActivity(reactApplicationContext.packageManager) != null -> "intent"
                else -> null
            }
        )
    }

    @ReactMethod
    fun startListening(locale: String?) {
        val context = reactApplicationContext

        // Try SpeechRecognizer first (inline, no UI)
        if (SpeechRecognizer.isRecognitionAvailable(context)) {
            startInlineSpeechRecognizer(locale)
            return
        }

        // Fallback: launch system speech recognition UI (works on NVIDIA Shield via Google)
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
            if (!locale.isNullOrEmpty()) {
                putExtra(RecognizerIntent.EXTRA_LANGUAGE, locale)
            }
        }

        val activity = reactApplicationContext.currentActivity
        if (activity != null && intent.resolveActivity(context.packageManager) != null) {
            activity.startActivityForResult(intent, VOICE_REQUEST_CODE)
        } else {
            sendEvent("onVoiceError", "failed")
        }
    }

    private fun startInlineSpeechRecognizer(locale: String?) {
        UiThreadUtil.runOnUiThread {
            if (speechRecognizer != null) {
                // Existing recognizer: destroy first, then recreate after delay to avoid race condition
                stopRecognizerInternal()
                mainHandler.postDelayed({ createAndStartRecognizer(locale) }, 300)
            } else {
                createAndStartRecognizer(locale)
            }
        }
    }

    private fun createAndStartRecognizer(locale: String?) {
        // Prefer Activity context (required on some Android TV devices), fallback to app context
        val ctx: Context = reactApplicationContext.currentActivity ?: reactApplicationContext
        try {
            Log.d(TAG, "createAndStartRecognizer with context=${ctx.javaClass.simpleName}")
            speechRecognizer = SpeechRecognizer.createSpeechRecognizer(ctx).apply {
                setRecognitionListener(object : RecognitionListener {
                    override fun onReadyForSpeech(params: Bundle?) {
                        Log.d(TAG, "onReadyForSpeech")
                        sendEvent("onListeningStarted", "ready")
                    }

                    override fun onBeginningOfSpeech() {
                        Log.d(TAG, "onBeginningOfSpeech")
                    }

                    override fun onResults(results: Bundle?) {
                        val matches = results?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                        val text = matches?.firstOrNull() ?: ""
                        sendEvent("onVoiceResult", text)
                    }

                    override fun onPartialResults(partialResults: Bundle?) {}
                    override fun onRmsChanged(rmsdB: Float) {}
                    override fun onBufferReceived(buffer: ByteArray?) {}
                    override fun onEndOfSpeech() {}

                    override fun onError(error: Int) {
                        // La raison, lue par `useSpeechRecognition` : ce que l'écran en dira.
                        val reason = when (error) {
                            SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> "unheard"
                            SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> "denied"
                            else -> "failed"
                        }
                        Log.w(TAG, "onError: $reason (code=$error)")
                        sendEvent("onVoiceError", reason)
                    }

                    override fun onEvent(eventType: Int, params: Bundle?) {}
                })
            }

            val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
                putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
                // Un titre se dit d'un souffle : une seconde et demie de silence, et l'on cherche.
                putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_COMPLETE_SILENCE_LENGTH_MILLIS, 1500L)
                putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_POSSIBLY_COMPLETE_SILENCE_LENGTH_MILLIS, 1500L)
                if (!locale.isNullOrEmpty()) {
                    putExtra(RecognizerIntent.EXTRA_LANGUAGE, locale)
                }
            }

            speechRecognizer?.startListening(intent)
        } catch (e: Exception) {
            Log.e(TAG, "createAndStartRecognizer error", e)
            sendEvent("onVoiceError", "failed")
        }
    }

    @ReactMethod
    fun stopListening() {
        UiThreadUtil.runOnUiThread {
            speechRecognizer?.stopListening()
        }
    }

    /** L'écran est parti : le micro se coupe, rien n'est rendu. */
    @ReactMethod
    fun cancel() {
        UiThreadUtil.runOnUiThread { stopRecognizerInternal() }
    }

    private fun stopRecognizerInternal() {
        mainHandler.removeCallbacksAndMessages(null)
        speechRecognizer?.destroy()
        speechRecognizer = null
    }

    private fun sendEvent(eventName: String, data: String) {
        reactApplicationContext
            .getJSModule(DeviceEventManagerModule.RCTDeviceEventEmitter::class.java)
            .emit(eventName, data)
    }

    // ActivityEventListener — handle result from fallback intent and permission requests
    override fun onActivityResult(activity: Activity, requestCode: Int, resultCode: Int, data: Intent?) {
        if (requestCode == VOICE_REQUEST_CODE) {
            if (resultCode == Activity.RESULT_OK && data != null) {
                val matches = data.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)
                val text = matches?.firstOrNull() ?: ""
                sendEvent("onVoiceResult", text)
            } else {
                sendEvent("onVoiceError", "cancelled")
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        // Not needed
    }

    /** `onCatalystInstanceDestroy()` existe toujours — méthode par défaut de
     *  NativeModule — mais RN 0.81 ne l'appelle PLUS : la destruction passe par
     *  `invalidate()` (ModuleHolder, TurboModuleManager). La garder aurait laissé
     *  le SpeechRecognizer vivant après le démontage du module. */
    override fun invalidate() {
        UiThreadUtil.runOnUiThread {
            stopRecognizerInternal()
        }
        super.invalidate()
    }

    @ReactMethod
    fun addListener(eventName: String) {
        // Required for RN event emitter
    }

    @ReactMethod
    fun removeListeners(count: Int) {
        // Required for RN event emitter
    }
}
