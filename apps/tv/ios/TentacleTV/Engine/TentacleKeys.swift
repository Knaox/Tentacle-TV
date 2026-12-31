import Foundation

/// Les clés de l'app ne sont pas encore lisibles (jamais ici : les réglages de tvOS se lisent dès le lancement).
struct TentacleKeysNotReady: Error {}

/// Les clés de l'app telles que le MOTEUR les lit et les écrit (`TentacleHost`), sur l'Apple TV : les réglages de
/// l'app (`NSUserDefaults`), ceux que le JavaScript lit déjà par `Settings` (`src/storage/RNStorageAdapter.ts`).
/// Une seule vérité, aucune copie : tvOS n'a pas d'autre rangement durable.
///
/// Le jumeau du mobile est `packages/core-native/ios/TentacleKeys.swift` (même nom, mêmes fonctions, un par app) ;
/// celui d'Android TV, `apps/tv/android/engine/…/TvKeys.kt`.
///
/// Le moteur n'ÉCRIT que les clés que l'app lui a ouvertes : deux maîtres pour une clé de session, c'est un compte
/// déconnecté sans raison. ⚠️ Des jetons passent ici : rien ne se journalise.
enum TentacleKeys {
    private struct ClosedKey: Error {}

    private static let lock = NSLock()
    /// Une clé, ou une FAMILLE finie par « : » (une par compte). La liste : tv-core `engine/engineKeys.ts`.
    private static var opened: [String] = []
    private static var onEngineWrite: ((String) -> Void)?

    static func read(_ key: String) throws -> String? {
        UserDefaults.standard.object(forKey: key) as? String
    }

    /// `nil` efface. Le JavaScript voit la valeur neuve avant d'apprendre le nom de la clé : `Settings` suit les
    /// réglages du système, et sa nouvelle part d'ici même, pendant l'écriture.
    static func write(_ key: String, _ value: String?) throws {
        let (open, tell) = lock.withLock { (isOpen(key), onEngineWrite) }
        guard open else { throw ClosedKey() }
        if let value {
            UserDefaults.standard.set(value, forKey: key)
        } else {
            UserDefaults.standard.removeObject(forKey: key)
        }
        tell?(key)
    }

    static func open(_ keys: [String]) {
        lock.withLock { opened = keys }
    }

    /// Prévenu du NOM de chaque clé que le moteur vient d'écrire.
    static func listen(_ listener: ((String) -> Void)?) {
        lock.withLock { onEngineWrite = listener }
    }

    private static func isOpen(_ key: String) -> Bool {
        opened.contains { $0 == key || ($0.hasSuffix(":") && key.hasPrefix($0)) }
    }
}
