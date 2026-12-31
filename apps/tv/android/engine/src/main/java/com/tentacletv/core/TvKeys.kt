package com.tentacletv.core

import android.content.ContentValues
import android.content.Context
import android.database.sqlite.SQLiteDatabase
import com.reactnativecommunity.asyncstorage.AsyncLocalStorageUtil
import com.reactnativecommunity.asyncstorage.ReactDatabaseSupplier

/** Les clés de l'app ne sont pas encore lisibles (jamais ici : la base d'AsyncStorage s'ouvre à la demande). */
internal class KeysNotReady : IllegalStateException("not_ready")

/**
 * Les clés de l'app telles que le MOTEUR les lit et les écrit ([TentacleHost]), sur Android TV : la base d'AsyncStorage,
 * celle que le JavaScript remplit déjà (`src/storage/RNStorageAdapter.ts`). Une seule vérité, aucune copie.
 *
 * Le jumeau du mobile est `packages/core-native/…/TentacleKeys.kt` (même nom, mêmes fonctions, un par app) ; celui de
 * l'Apple TV, `ios/TentacleTV/Engine/TentacleKeys.swift`.
 *
 * Le moteur n'ÉCRIT que les clés que l'app lui a ouvertes : deux maîtres pour une clé de session, c'est un compte déconnecté
 * sans raison. ⚠️ Des jetons passent ici : rien ne se journalise.
 */
internal object TentacleKeys {
  private class ClosedKey : IllegalStateException("closed_key")

  // La table d'AsyncStorage 2 (`ReactDatabaseSupplier`) : ses noms ne sont pas publics.
  private const val TABLE = "catalystLocalStorage"
  private const val KEY = "key"
  private const val VALUE = "value"

  /** Une clé, ou une FAMILLE finie par « : » (une par compte). La liste : tv-core `engine/engineKeys.ts`. */
  @Volatile private var opened: Set<String> = emptySet()

  /** Prévenu du NOM de chaque clé que le moteur vient d'écrire ; le JavaScript relit la valeur ([read]). */
  @Volatile var onEngineWrite: ((String) -> Unit)? = null

  fun open(keys: Collection<String>) {
    opened = keys.toSet()
  }

  fun read(context: Context, key: String): String? = AsyncLocalStorageUtil.getItemImpl(database(context), key)

  /** `null` efface. */
  fun write(context: Context, key: String, value: String?) {
    if (!isOpen(key)) throw ClosedKey()
    val database = database(context)
    if (value == null) {
      database.delete(TABLE, "$KEY=?", arrayOf(key))
    } else {
      val row = ContentValues().apply {
        put(KEY, key)
        put(VALUE, value)
      }
      database.insertWithOnConflict(TABLE, null, row, SQLiteDatabase.CONFLICT_REPLACE).also { check(it != -1L) { "failed" } }
    }
    onEngineWrite?.invoke(key)
  }

  private fun isOpen(key: String): Boolean = key in opened || opened.any { it.endsWith(":") && key.startsWith(it) }

  /** La base d'AsyncStorage, la même connexion que lui : les deux ne se verrouillent pas l'un l'autre. */
  private fun database(context: Context): SQLiteDatabase = ReactDatabaseSupplier.getInstance(context.applicationContext).get()
}
