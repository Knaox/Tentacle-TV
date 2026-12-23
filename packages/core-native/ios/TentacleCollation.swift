import Foundation

/// Classer des textes comme `Intl.Collator` : sur iOS, le moteur JavaScript (Hermes) compare par
/// `NSString`, avec ces mêmes options.
struct TentacleCollation {
  private let options: NSString.CompareOptions
  private let locale: Locale

  /// `collation` : le `TextCollation` du moteur (`locale`, `sensitivity`, `numeric`).
  init(_ collation: [String: Any]) {
    var options: NSString.CompareOptions
    switch collation["sensitivity"] as? String {
    case "base": options = [.caseInsensitive, .diacriticInsensitive]
    case "accent": options = .caseInsensitive
    case "case": options = .diacriticInsensitive
    default: options = []
    }
    if collation["numeric"] as? Bool == true { options.insert(.numeric) }
    self.options = options
    locale = (collation["locale"] as? String).map(Locale.init(identifier:)) ?? .current
  }

  /// Le rang de chaque clé, dans l'ordre des clés ; deux clés égales pour la langue ont le même.
  func ranks(_ keys: [String]) -> [Int] {
    let order = keys.indices.sorted { left, right in
      let compared = compare(keys[left], keys[right])
      return compared == .orderedSame ? left < right : compared == .orderedAscending
    }
    var ranks = [Int](repeating: 0, count: keys.count)
    var rank = 0
    for (position, index) in order.enumerated() {
      if position > 0, compare(keys[order[position - 1]], keys[index]) != .orderedSame { rank += 1 }
      ranks[index] = rank
    }
    return ranks
  }

  private func compare(_ left: String, _ right: String) -> ComparisonResult {
    left.compare(right, options: options, range: nil, locale: locale)
  }
}
