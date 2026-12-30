package com.tentacletv.device

import android.util.Base64
import com.facebook.react.bridge.Arguments
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.bridge.ReactContextBaseJavaModule
import com.facebook.react.bridge.ReactMethod
import com.facebook.react.bridge.WritableMap
import java.security.MessageDigest
import java.security.SecureRandom

/**
 * Le SECRET d'une connexion rapide (`TentacleSecret` côté JS, tv-core
 * `session/quickConnect`) : 32 octets du générateur du système, et l'empreinte
 * SHA-256 du texte — la seule des deux qui part à la demande. Le JavaScript de
 * Hermes n'a ni l'un ni l'autre : `Math.random` ne fait pas un secret.
 *
 * Tous deux en base64url sans remplissage ; rien n'est gardé ni journalisé.
 */
class SecretModule(reactContext: ReactApplicationContext) : ReactContextBaseJavaModule(reactContext) {
  override fun getName(): String = "TentacleSecret"

  @ReactMethod(isBlockingSynchronousMethod = true)
  fun draw(): WritableMap {
    val secret = base64Url(ByteArray(SECRET_BYTES).also(SecureRandom()::nextBytes))
    val digest = MessageDigest.getInstance("SHA-256").digest(secret.toByteArray(Charsets.UTF_8))
    return Arguments.createMap().apply {
      putString("secret", secret)
      putString("verifier", base64Url(digest))
    }
  }

  private companion object {
    const val SECRET_BYTES = 32
    fun base64Url(bytes: ByteArray): String = Base64.encodeToString(bytes, Base64.URL_SAFE or Base64.NO_PADDING or Base64.NO_WRAP)
  }
}
