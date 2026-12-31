package com.tentacletv.perf

/**
 * Le MODE DE MESURE d'Android TV, éteint par défaut. Il s'allume sans
 * reconstruire l'app, sur n'importe quelle build (celle du Play Store
 * comprise) :
 *
 *   adb shell setprop debug.tentacle.perf 1    puis relancer l'app
 *   adb logcat -s TentaclePerf                 le journal « [perf] »
 *   adb shell setprop debug.tentacle.perf 0    pour l'éteindre
 *   adb shell setprop debug.tentacle.perf 2    mesure, et relève en plus la taille des images (`ImageAudit`)
 *
 * Éteint, il ne coûte rien : la propriété est lue une fois, aucun écouteur
 * n'est posé, aucun fil n'est créé, et le JS n'appelle jamais le module.
 * Procédure et seuils : `docs/tv-navigation/android-perf.md`.
 */
internal object PerfConfig {
  private const val PROPERTY = "debug.tentacle.perf"

  private val level: String? by lazy { systemProperty(PROPERTY) }

  val enabled: Boolean by lazy { level == "1" || level == "2" }

  /** Le relevé des images montées, à chaque repos (`ImageAudit`). */
  val imageAudit: Boolean by lazy { level == "2" }

  /**
   * Les EFFETS COUPÉS pour mesurer leur coût (lot Lite, L1) — l'app de MESURE
   * seulement (`-PtentaclePerfApp=1`, paquet `….perf`) : dans l'app livrée,
   * la liste est toujours vide, quoi que dise la propriété.
   *
   *   adb shell setprop debug.tentacle.fx blur,glass    puis relancer l'app
   *   adb shell setprop debug.tentacle.fx none          pour tout rendre
   *
   * Noms reconnus : `perfFx.ts` (JS).
   */
  fun effectsOff(packageName: String): List<String> {
    if (!packageName.endsWith(".perf")) return emptyList()
    return systemProperty(FX_PROPERTY).orEmpty().split(',').map { it.trim() }.filter { it.isNotEmpty() && it != "none" }
  }

  private const val FX_PROPERTY = "debug.tentacle.fx"

  /** `android.os.SystemProperties` est caché du SDK : lu par réflexion, une fois. */
  private fun systemProperty(name: String): String? = try {
    Class.forName("android.os.SystemProperties").getMethod("get", String::class.java).invoke(null, name) as? String
  } catch (_: Throwable) {
    null
  }
}
