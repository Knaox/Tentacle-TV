//
//  VoiceSearch.swift
//  TentacleTV (tvOS / Apple TV)
//
//  La recherche dictée à la Siri Remote, depuis n'importe quel écran.
//
//  tvOS ne donne ni le micro ni son bouton aux apps, et TENIR ce bouton hors du
//  clavier système appelle toujours Siri. Un appui BREF, lui, ouvre la dictée du
//  système par-dessus l'app au premier plan, si elle déclare qu'elle sait
//  chercher (`ShowInAppSearchResultsIntent`) ; la phrase lui est remise au
//  relâchement. C'est ce que l'aide d'Apple appelle « la dictée pour effectuer
//  des recherches dans les apps compatibles ».
//
//  Rien à demander à l'utilisateur, aucune autorisation : l'app ne reçoit que
//  le texte. Il n'est ni gardé ni journalisé ici.
//

import AppIntents
import Foundation

/// La dernière phrase, jusqu'à ce que le JavaScript la prenne : l'intention peut
/// lancer l'app, bien avant qu'il ne tourne.
final class VoiceSearchInbox: @unchecked Sendable {
  static let shared = VoiceSearchInbox()
  static let arrived = Notification.Name("TentacleVoiceSearchArrived")

  private let lock = NSLock()
  private var phrase: String?

  func put(_ text: String) {
    lock.lock()
    phrase = text
    lock.unlock()
    NotificationCenter.default.post(name: Self.arrived, object: nil)
  }

  func take() -> String? {
    lock.lock()
    defer { lock.unlock() }
    defer { phrase = nil }
    return phrase
  }
}

@available(tvOS 17.2, *)
struct SearchTentacleIntent: ShowInAppSearchResultsIntent {
  static let title: LocalizedStringResource = "Search Tentacle TV"
  static let searchScopes: [StringSearchScope] = [.general, .movies, .tv]

  @Parameter(title: "Search")
  var criteria: StringSearchCriteria

  func perform() async throws -> some IntentResult {
    VoiceSearchInbox.shared.put(criteria.term)
    return .result()
  }
}

/// Le pont : un évènement SANS texte (« une phrase est là »), puis `take`, qui la
/// rend une seule fois. Le JavaScript l'appelle aussi à son démarrage.
@objc(TentacleVoiceSearch)
final class TentacleVoiceSearch: RCTEventEmitter, @unchecked Sendable {
  private static let event = "voiceSearch"
  private var observer: NSObjectProtocol?

  override static func requiresMainQueueSetup() -> Bool { false }
  override func supportedEvents() -> [String]! { [Self.event] }

  override func startObserving() {
    observer = NotificationCenter.default.addObserver(forName: VoiceSearchInbox.arrived, object: nil, queue: nil) { [weak self] _ in
      self?.sendEvent(withName: Self.event, body: nil)
    }
  }

  override func stopObserving() {
    if let observer { NotificationCenter.default.removeObserver(observer) }
    observer = nil
  }

  /// `supported` : l'appui bref existe sur ce système (tvOS 17.2).
  override func constantsToExport() -> [AnyHashable: Any]! {
    if #available(tvOS 17.2, *) { return ["supported": true] }
    return ["supported": false]
  }

  @objc(take:rejecter:)
  func take(_ resolve: RCTPromiseResolveBlock, rejecter _: RCTPromiseRejectBlock) {
    resolve(VoiceSearchInbox.shared.take())
  }
}
