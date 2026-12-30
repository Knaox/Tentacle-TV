import Foundation

/// La porte du moteur Rust pour l'app TV (ancienne architecture RN : `RCT_EXTERN_MODULE` dans
/// TentacleEngine.m). Trois fonctions relayées — démarrer, envoyer une intention, écouter — et le
/// coffre du trousseau. Aucune règle ici : des messages JSON, passés tels quels.
///
/// Le mobile a le même relais en module Expo (`packages/core-native/ios/TentacleCoreModule.swift`) ;
/// l'app TV n'embarque pas Expo. Elle en partage les pièces qui n'en dépendent pas :
/// `TentacleCoreBridge` (la liaison C) et `TentacleVault` (le trousseau).
///
/// Les demandes du moteur à la plateforme (stockage, identité) sont servies par le JavaScript
/// (`apps/tv/src/core/nativeDoor.ts`) : le stockage de la TV y est déjà synchrone, et une TV n'a rien
/// à faire quand il dort. D'où l'absence de `serveHost` : sans service, le moteur demande à ses abonnés.
///
/// ⚠️ Ces messages portent des jetons : rien ne se journalise, et un échec ne dit que « failed ».
@objc(TentacleEngine)
final class TentacleEngine: RCTEventEmitter, @unchecked Sendable {
    private static let event = "TentacleCoreEvent"
    /// L'écoute de CE module : un rechargement du JavaScript le recrée, et rend la sienne.
    private var listening: TentacleCoreHandle?
    /// Le trousseau peut attendre le système : jamais sur le fil du JavaScript.
    private let queue = DispatchQueue(label: "tv.tentacle.engine", qos: .userInitiated)

    override class func requiresMainQueueSetup() -> Bool { false }
    override func supportedEvents() -> [String]! { [Self.event] }

    override func startObserving() {
        listening = TentacleCoreBridge.subscribe { [weak self] json in
            self?.sendEvent(withName: Self.event, body: ["json": json])
        }
    }

    override func stopObserving() { stopListening() }

    override func invalidate() {
        stopListening()
        super.invalidate()
    }

    private func stopListening() {
        listening?.close()
        listening = nil
    }

    /// 0 : démarré, ou déjà là ; sinon le code de l'échec (`tentacle_core.h`). Ouvre la base : hors du fil principal.
    @objc func start(_ configJson: String,
                     resolver resolve: @escaping RCTPromiseResolveBlock,
                     rejecter reject: @escaping RCTPromiseRejectBlock) {
        queue.async { resolve(TentacleCoreBridge.start(Self.completed(configJson))) }
    }

    /// Une réponse, toujours : un refus en est une.
    @objc func dispatch(_ intentJson: String,
                        resolver resolve: @escaping RCTPromiseResolveBlock,
                        rejecter reject: @escaping RCTPromiseRejectBlock) {
        TentacleCoreBridge.dispatch(intentJson) { json in resolve(json) }
    }

    @objc func vaultGet(_ key: String,
                        resolver resolve: @escaping RCTPromiseResolveBlock,
                        rejecter reject: @escaping RCTPromiseRejectBlock) {
        settle(resolve, reject) { try TentacleVault.get(key) }
    }

    @objc func vaultSet(_ key: String,
                        value: String,
                        resolver resolve: @escaping RCTPromiseResolveBlock,
                        rejecter reject: @escaping RCTPromiseRejectBlock) {
        settle(resolve, reject) {
            try TentacleVault.set(key, value)
            return nil
        }
    }

    @objc func vaultRemove(_ key: String,
                           resolver resolve: @escaping RCTPromiseResolveBlock,
                           rejecter reject: @escaping RCTPromiseRejectBlock) {
        settle(resolve, reject) {
            try TentacleVault.remove(key)
            return nil
        }
    }

    private func settle(_ resolve: @escaping RCTPromiseResolveBlock,
                        _ reject: @escaping RCTPromiseRejectBlock,
                        _ work: @escaping () throws -> String?) {
        queue.async {
            do {
                resolve(try work())
            } catch {
                // Le message du système ne remonte pas : il pourrait porter une valeur.
                reject("failed", "failed", nil)
            }
        }
    }

    /// La configuration, complétée du chemin de la base. tvOS n'a AUCUN stockage durable pour des fichiers :
    /// « Caches », que le système peut vider. La base n'y garde que ce qui se redemande ; la session, elle, est dans
    /// les réglages de l'app et au trousseau.
    private static func completed(_ configJson: String) -> String {
        guard
            var config = (try? JSONSerialization.jsonObject(with: Data(configJson.utf8))) as? [String: Any],
            config["databasePath"] == nil,
            let caches = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first
        else { return configJson }
        let directory = caches.appendingPathComponent("tentacle-core", isDirectory: true)
        try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        config["databasePath"] = directory.appendingPathComponent("core.db").path
        guard let completed = try? JSONSerialization.data(withJSONObject: config) else { return configJson }
        return String(decoding: completed, as: UTF8.self)
    }
}
