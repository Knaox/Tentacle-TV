package com.tentacletv.core

import android.content.Context
import android.util.AtomicFile
import java.io.File
import java.io.IOException
import java.util.concurrent.Executors
import org.json.JSONArray
import org.json.JSONObject

/**
 * La COPIE NATIVE des clés `tentacle_*` de l'app — ce que le moteur lit et écrit sans attendre le
 * JavaScript, et que le JavaScript lit de façon synchrone. Le jumeau de `TentacleStore.swift`.
 *
 * AsyncStorage reste la RÉFÉRENCE tant que le mobile garde des règles en TypeScript : lui seul est lu
 * par une version antérieure de l'app. Cette copie n'en décide pas : la règle de réconciliation est
 * en TypeScript (`apps/mobile/src/storage/reconcile.ts`), écrite et éprouvée une fois.
 *
 * Le CARNET ([pending]) : toute clé écrite ici et pas encore recopiée dans AsyncStorage, avec la
 * valeur qu'AsyncStorage avait alors. Une app tuée entre les deux ne perd rien ; un AsyncStorage qui
 * ne vaut plus cette valeur a été écrit par quelqu'un d'autre depuis, et l'emporte.
 *
 * Les SECRETS n'y sont jamais : [TentacleSecrets].
 */
internal class TentacleStore(file: File) {
  /** Copie jamais remplie : une clé absente d'ici ne veut rien dire. */
  class NotFilled : IllegalStateException("not_filled")

  /** Une clé que l'app n'a pas ouverte au moteur. */
  class ClosedKey : IllegalStateException("closed_key")

  private val file = AtomicFile(file)
  private val lock = Any()
  private val disk = Executors.newSingleThreadExecutor { Thread(it, "tentacle-store") }

  private var values = HashMap<String, String>()

  /** Clé → ce qu'AsyncStorage en avait (`null` : absente). */
  private var pending = HashMap<String, String?>()

  /** Ce que le moteur peut écrire (`apps/mobile/src/core/engineKeys.ts`). */
  private var engineKeys: Set<String> = emptySet()

  /**
   * Faux tant que la copie n'a jamais été remplie (ou qu'elle est illisible) : le moteur n'y lit pas
   * « absente » une clé que personne n'a encore copiée.
   */
  private var filled = false
  private var revision = 0
  private var flushing = false

  /**
   * Prévenu du NOM de la clé que le moteur vient d'écrire. Le JavaScript relit la valeur ici : un
   * évènement en retard ne remet jamais une vieille valeur.
   */
  @Volatile private var onEngineWrite: ((String) -> Unit)? = null

  init {
    runCatching { JSONObject(String(this.file.readFully(), Charsets.UTF_8)) }.getOrNull()?.let { read ->
      runCatching {
        val readValues = strings(read.getJSONObject("values"))
        val readPending = nullableStrings(read.getJSONObject("pending"))
        val keys = read.getJSONArray("engineKeys")
        values = readValues
        pending = readPending
        engineKeys = (0 until keys.length()).map(keys::getString).toSet()
        filled = true
      }
    }
  }

  // Le JavaScript

  /** Tout ce que la copie contient, et le numéro de cet état, en JSON. */
  fun snapshot(): String = synchronized(lock) {
    JSONObject().put("revision", revision).put("filled", filled)
      .put("values", JSONObject(values as Map<*, *>)).put("pending", nullable(pending)).toString()
  }

  /**
   * Remplace tout, d'un bloc (`{"values":…,"pending":…}`) — seulement si rien n'a bougé depuis l'état
   * lu. Faux : à refaire.
   */
  fun replace(seen: Int, json: String): Boolean {
    val next = JSONObject(json)
    val nextValues = strings(next.getJSONObject("values"))
    val nextPending = nullableStrings(next.getJSONObject("pending"))
    synchronized(lock) {
      if (seen != revision) return false
      values = nextValues
      pending = nextPending
      filled = true
      revision += 1
    }
    flush()
    return true
  }

  fun get(key: String): String? = synchronized(lock) { values[key] }

  /** L'app écrit (`null` : efface) ; elle accuse ([acknowledge]) quand AsyncStorage l'a pris. */
  fun write(key: String, value: String?) {
    synchronized(lock) { put(key, value) }
    flush()
  }

  /** AsyncStorage tient `value` pour cette clé : elle quitte le carnet, si elle n'a pas changé depuis. */
  fun acknowledge(key: String, value: String?) {
    synchronized(lock) {
      if (!pending.containsKey(key) || values[key] != value) return
      pending.remove(key)
      revision += 1
    }
    flush()
  }

  /** Le contenu de l'app effacé (« Vider le cache ») : la copie repart remplie, et vide. */
  fun clear() {
    synchronized(lock) {
      values.clear()
      pending.clear()
      revision += 1
    }
    flush()
  }

  fun setEngineKeys(keys: List<String>) {
    synchronized(lock) {
      if (engineKeys == keys.toSet()) return
      engineKeys = keys.toSet()
      if (!filled) return
    }
    flush()
  }

  fun listen(listener: ((String) -> Unit)?) {
    onEngineWrite = listener
  }

  // Le moteur

  fun engineGet(key: String): String? = synchronized(lock) {
    if (!filled) throw NotFilled()
    values[key]
  }

  /** Une écriture du moteur : sur le disque AVANT de lui répondre, puis dite au JavaScript. */
  fun engineWrite(key: String, value: String?) {
    synchronized(lock) {
      if (!filled) throw NotFilled()
      if (!opens(key)) throw ClosedKey()
      put(key, value)
    }
    disk.submit { save() }.get()
    announce(key)
  }

  /** Le moteur peut-il écrire cette clé ? Les secrets suivent la même règle. */
  fun isOpen(key: String): Boolean = synchronized(lock) { opens(key) }

  /** Une clé ouverte, ou d'une FAMILLE ouverte : « tentacle_trailer_subtitle: » en ouvre une par compte. */
  private fun opens(key: String): Boolean = key in engineKeys || engineKeys.any { it.endsWith(":") && key.startsWith(it) }

  fun announce(key: String) {
    onEngineWrite?.invoke(key)
  }

  // Le disque

  /** À appeler verrou tenu. La première écriture d'une clé retient ce qu'AsyncStorage en avait. */
  private fun put(key: String, value: String?) {
    val before = values[key]
    if (before == value) return
    if (!pending.containsKey(key)) pending[key] = before
    if (value == null) values.remove(key) else values[key] = value
    revision += 1
  }

  /** Un seul enregistrement en attente à la fois : il emporte tout ce qui s'est écrit entre-temps. */
  private fun flush() {
    synchronized(lock) {
      if (flushing) return
      flushing = true
    }
    disk.execute { runCatching(::save) }
  }

  /** Remplacement atomique : une app tuée pendant l'écriture garde le fichier d'avant, entier. */
  private fun save() {
    val text = synchronized(lock) {
      flushing = false
      JSONObject().put("format", 1).put("values", JSONObject(values as Map<*, *>))
        .put("pending", nullable(pending)).put("engineKeys", JSONArray(engineKeys)).toString()
    }
    val stream = file.startWrite()
    try {
      stream.write(text.toByteArray(Charsets.UTF_8))
      file.finishWrite(stream)
    } catch (error: IOException) {
      file.failWrite(stream)
      throw error
    }
  }

  companion object {
    @Volatile private var instance: TentacleStore? = null

    /**
     * La copie de l'app. Hors de la sauvegarde de Google (`noBackupFilesDir`), comme AsyncStorage : un
     * téléphone restauré n'a pas les jetons qui vont avec.
     */
    fun shared(context: Context): TentacleStore = instance ?: synchronized(this) {
      instance ?: run {
        val directory = File(context.applicationContext.noBackupFilesDir, "tentacle-core").apply { mkdirs() }
        TentacleStore(File(directory, "tentacle-store.json")).also { instance = it }
      }
    }

    private fun strings(json: JSONObject): HashMap<String, String> =
      HashMap<String, String>().apply { for (key in json.keys()) put(key, json.getString(key)) }

    private fun nullableStrings(json: JSONObject): HashMap<String, String?> =
      HashMap<String, String?>().apply { for (key in json.keys()) put(key, if (json.isNull(key)) null else json.getString(key)) }

    private fun nullable(map: Map<String, String?>): JSONObject =
      JSONObject().apply { for ((key, value) in map) put(key, value ?: JSONObject.NULL) }
  }
}
