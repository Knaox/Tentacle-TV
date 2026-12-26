package com.tentacletv.core

import android.content.Context
import android.content.SharedPreferences
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Le COFFRE de la plateforme, offert au moteur comme service de l'hôte (`vaultGet`, `vaultSet`,
 * `vaultRemove`). Le jumeau de `TentacleVault.swift`.
 *
 * Une clé AES-GCM née dans le Keystore d'Android (elle n'en sort jamais) chiffre chaque valeur ;
 * le texte chiffré (vecteur d'initialisation + données, en base64) dort dans des préférences
 * privées de l'app. Aucune dépendance de plus : ni androidx.security, ni Tink.
 *
 * ⚠️ Les valeurs sont des JETONS : rien ici ne les journalise. Un échec du Keystore est une
 * exception — à taire, son message pourrait porter une valeur. Le Keystore peut attendre le
 * matériel : jamais sur le fil principal.
 */
object TentacleVault {
  private const val KEYSTORE = "AndroidKeyStore"
  private const val ALIAS = "tentacle_core_vault"
  private const val PREFERENCES = "tentacle_core_vault"
  private const val TRANSFORMATION = "AES/GCM/NoPadding"
  private const val IV_BYTES = 12
  private const val TAG_BITS = 128

  /** La valeur d'une clé ; `null` si elle n'existe pas. */
  fun get(context: Context, key: String): String? =
    preferences(context).getString(key, null)?.let(::open)

  fun set(context: Context, key: String, value: String) {
    check(preferences(context).edit().putString(key, seal(value)).commit()) { "failed" }
  }

  fun remove(context: Context, key: String) {
    check(preferences(context).edit().remove(key).commit()) { "failed" }
  }

  /** Tout le coffre du moteur, d'un coup. */
  fun clear(context: Context) {
    check(preferences(context).edit().clear().commit()) { "failed" }
  }

  private fun preferences(context: Context): SharedPreferences =
    context.applicationContext.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)

  private fun seal(value: String): String {
    val cipher = Cipher.getInstance(TRANSFORMATION)
    cipher.init(Cipher.ENCRYPT_MODE, secretKey())
    val sealed = cipher.iv + cipher.doFinal(value.toByteArray(Charsets.UTF_8))
    return Base64.encodeToString(sealed, Base64.NO_WRAP)
  }

  private fun open(text: String): String {
    val sealed = Base64.decode(text, Base64.NO_WRAP)
    val cipher = Cipher.getInstance(TRANSFORMATION)
    cipher.init(Cipher.DECRYPT_MODE, secretKey(), GCMParameterSpec(TAG_BITS, sealed, 0, IV_BYTES))
    return String(cipher.doFinal(sealed, IV_BYTES, sealed.size - IV_BYTES), Charsets.UTF_8)
  }

  @Synchronized
  private fun secretKey(): SecretKey {
    val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
    (store.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
    val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
    generator.init(
      KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
        .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
        .setKeySize(256)
        .build(),
    )
    return generator.generateKey()
  }
}
