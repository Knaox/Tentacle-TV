// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/Logger.swift, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV : le journal
// du système, sans adresse ni jeton, commentaires en français.
import Foundation
import os

/// Journal du lecteur avancé : les avertissements et les erreurs vont au journal du téléphone, le reste seulement en
/// développement. L'adresse d'un film (elle porte le jeton de la session) et tout jeton cité à part n'y paraissent jamais :
/// mêmes règles que `MpvLogRedaction.kt`.
final class MpvLogger: Sendable {
  static let shared = MpvLogger()
  private let system = Logger(subsystem: "app.tentacletv.mpv", category: "mpv")

  private init() {}

  func log(_ message: String, type: String = "Info") {
    let line = Self.redact(message)
    switch type {
    case "Error": system.error("\(line, privacy: .public)")
    case "Warn": system.warning("\(line, privacy: .public)")
    default:
      #if DEBUG
      system.info("\(line, privacy: .public)")
      #endif
    }
  }

  private static let secrets: [(NSRegularExpression, String)] = [
    (#"\b([a-zA-Z][a-zA-Z0-9+.-]*://)[^\s'"]+"#, "$1…"),
    (#"(?i)\b(authorization\s*[:=]).*"#, "$1…"),
    (#"(?i)((?:api_?key|token)\s*[=:]\s*)("[^"]*"|[^\s&'",]+)"#, "$1…"),
  ].compactMap { pattern, kept in (try? NSRegularExpression(pattern: pattern)).map { ($0, kept) } }

  static func redact(_ line: String) -> String {
    secrets.reduce(line) { text, secret in
      secret.0.stringByReplacingMatches(in: text, range: NSRange(text.startIndex..., in: text), withTemplate: secret.1)
    }
  }
}
