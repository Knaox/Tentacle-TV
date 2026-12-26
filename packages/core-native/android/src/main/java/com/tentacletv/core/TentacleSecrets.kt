package com.tentacletv.core

import android.content.Context
import android.content.SharedPreferences
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.BadPaddingException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import org.json.JSONObject

/**
 * Les SECRETS de l'app — le jeton, la réserve du compte pendant un profil, les identifiants gardés —
 * lus et écrits EXACTEMENT où expo-secure-store les range (préférences `SecureStore`, entrée
 * `key_v1-<clé>`, AES-GCM du Keystore) : une version antérieure de l'app les relit, rien ne se
 * déplace. Le jumeau de `TentacleSecrets.swift`.
 *
 * Le Keystore est LENT (40 ms, 84 au 95e centile) : une valeur se lit une fois par lancement, puis de
 * mémoire. ⚠️ Rien ici ne se journalise ; un échec est une exception à taire.
 */
internal object TentacleSecrets {
  val KEYS = setOf("tentacle_token", "tentacle_account_session", "tentacle_credentials")

  // Le format d'expo-secure-store 15 (`SecureStoreModule.kt`, `AESEncryptor.kt`) : ne pas renommer.
  private const val PREFERENCES = "SecureStore"
  private const val SERVICE = "key_v1"
  private const val CIPHER = "AES/GCM/NoPadding"
  private const val LEGACY_ALIAS = "$CIPHER:$SERVICE"
  private const val ALIAS = "$LEGACY_ALIAS:keystoreUnauthenticated"
  private const val KEYSTORE = "AndroidKeyStore"

  /** Ce qui a été lu ou écrit depuis le lancement : le JavaScript lit de façon synchrone. */
  private val known = HashMap<String, String?>()

  /** La valeur, relue une fois ; `null` si elle n'existe pas. Keystore pas prêt : exception, et la prochaine demande réessaie. */
  @Synchronized
  fun get(context: Context, key: String): String? {
    if (known.containsKey(key)) return known[key]
    val value = preferences(context).let { it.getString("$SERVICE-$key", null) ?: it.getString(key, null) }?.let(::open)
    known[key] = value
    return value
  }

  /** Ce que la mémoire en sait, sans toucher au Keystore. */
  @Synchronized
  fun peek(key: String): String? = known[key]

  /** Écrit, ou efface (`null`). */
  @Synchronized
  fun set(context: Context, key: String, value: String?) {
    val edit = preferences(context).edit().remove(key)
    if (value == null) edit.remove("$SERVICE-$key") else edit.putString("$SERVICE-$key", seal(value))
    check(edit.commit()) { "failed" }
    known[key] = value
  }

  private fun preferences(context: Context): SharedPreferences =
    context.applicationContext.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)

  private fun seal(value: String): String {
    val cipher = Cipher.getInstance(CIPHER)
    cipher.init(Cipher.ENCRYPT_MODE, existingKey(ALIAS) ?: createKey())
    val parameters = cipher.parameters.getParameterSpec(GCMParameterSpec::class.java)
    return JSONObject()
      .put("ct", Base64.encodeToString(cipher.doFinal(value.toByteArray(Charsets.UTF_8)), Base64.NO_WRAP))
      .put("iv", Base64.encodeToString(parameters.iv, Base64.NO_WRAP))
      .put("tlen", parameters.tLen)
      .put("scheme", "aes")
      .put("usesKeystoreSuffix", true)
      .put("keystoreAlias", SERVICE)
      .put("requireAuthentication", false)
      .toString()
  }

  /** `null` : l'entrée est d'une autre installation (clé disparue ou remplacée), comme expo-secure-store. */
  private fun open(text: String): String? {
    val item = JSONObject(text)
    if (item.optString("scheme") != "aes") return null
    val key = existingKey(if (item.optBoolean("usesKeystoreSuffix", false)) ALIAS else LEGACY_ALIAS) ?: return null
    val cipher = Cipher.getInstance(CIPHER)
    val iv = Base64.decode(item.getString("iv"), Base64.DEFAULT)
    cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(item.getInt("tlen"), iv))
    return try {
      String(cipher.doFinal(Base64.decode(item.getString("ct"), Base64.DEFAULT)), Charsets.UTF_8)
    } catch (_: BadPaddingException) {
      null
    }
  }

  private fun existingKey(alias: String): SecretKey? {
    val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
    return (store.getEntry(alias, null) as? KeyStore.SecretKeyEntry)?.secretKey
  }

  private fun createKey(): SecretKey {
    val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
    generator.init(
      KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
        .setKeySize(256)
        .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
        .build(),
    )
    return generator.generateKey()
  }
}
