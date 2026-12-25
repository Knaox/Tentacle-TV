package com.tentacletv.core

import android.icu.text.Collator
import android.icu.text.RuleBasedCollator
import android.icu.util.ULocale
import org.json.JSONObject

/**
 * Classer des textes comme `Intl.Collator` : sur Android, le moteur JavaScript (Hermes) compare par
 * l'ICU du système, avec ces mêmes réglages. `collation` : le `TextCollation` du moteur.
 */
internal class TentacleCollation(collation: JSONObject) {
  private val collator: Collator = run {
    val tag = if (collation.isNull("locale")) null else collation.getString("locale")
    val collator = Collator.getInstance(tag?.let(ULocale::forLanguageTag) ?: ULocale.getDefault())
    val rules = collator as? RuleBasedCollator
    when (collation.optString("sensitivity")) {
      "base" -> collator.strength = Collator.PRIMARY
      "accent" -> collator.strength = Collator.SECONDARY
      "case" -> {
        collator.strength = Collator.PRIMARY
        rules?.isCaseLevel = true
      }
      else -> collator.strength = Collator.TERTIARY
    }
    rules?.numericCollation = collation.optBoolean("numeric")
    collator
  }

  /** Le rang de chaque clé, dans l'ordre des clés ; deux clés égales pour la langue ont le même. */
  fun ranks(keys: List<String>): List<Int> {
    val order = keys.indices.sortedWith { left, right -> collator.compare(keys[left], keys[right]) }
    val ranks = IntArray(keys.size)
    var rank = 0
    order.forEachIndexed { position, index ->
      if (position > 0 && collator.compare(keys[order[position - 1]], keys[index]) != 0) rank += 1
      ranks[index] = rank
    }
    return ranks.asList()
  }
}
