import Foundation

/// La porte du moteur Rust, relayée au JavaScript de l'app TV (ancienne architecture de React Native :
/// `RCT_EXTERN_MODULE` dans TentacleEngine.m). Démarrer, envoyer une intention, écouter : des messages JSON passés tels
/// quels, aucune règle. Le jumeau Android est `TentacleEngineModule.kt`.
///
/// Le mobile a le même relais en module Expo (`packages/core-native/ios/TentacleCoreModule.swift`) ; l'app TV n'embarque
/// pas Expo. Tout le reste est COMMUN, compilé d'ici sans copie : la porte (`TentacleCore`), ce que la plateforme rend au
/// moteur (`TentacleHost` : clés, coffre, tri de texte, identité), le trousseau (`TentacleVault`). Seul le rangement des
/// clés est à la TV (`TentacleKeys`).
///
/// ⚠️ Ces messages portent des jetons : rien ne se journalise.
@objc(TentacleEngine)
final class TentacleEngine: RCTEventEmitter, @unchecked Sendable {
    private static let coreEvent = "TentacleCoreEvent"
    private static let keyEvent = "TentacleKeyWritten"
    private static let storageFailed: Int32 = 2
    /// L'écoute de CE module : un rechargement du JavaScript le recrée, et rend la sienne.
    private var subscription: TentacleCoreSubscription?
    /// Un fil à lui : démarrer ouvre la base, et les intentions partent dans l'ordre où l'app les pose.
    private let queue = DispatchQueue(label: "tv.tentacle.engine", qos: .userInitiated)

    override var methodQueue: DispatchQueue! { queue }
    override class func requiresMainQueueSetup() -> Bool { false }
    override func supportedEvents() -> [String]! { [Self.coreEvent, Self.keyEvent] }

    override func startObserving() {
        subscription = TentacleCore.shared.addListener { [weak self] json in
            self?.sendEvent(withName: Self.coreEvent, body: ["json": json])
        }
        TentacleKeys.listen { [weak self] key in self?.sendEvent(withName: Self.keyEvent, body: ["key": key]) }
    }

    override func stopObserving() {
        subscription?.cancel()
        subscription = nil
        TentacleKeys.listen(nil)
    }

    override func invalidate() {
        stopObserving()
        super.invalidate()
    }

    /// L'identité que l'app annonce à Jellyfin (JSON de `DeviceInfo`), et les clés que le moteur peut écrire.
    /// Rappelée quand elles changent ; toujours avant le démarrage.
    @objc func configure(_ deviceJson: String, engineKeys: [String]) {
        TentacleCore.shared.host.setDevice(deviceJson)
        TentacleKeys.open(engineKeys)
    }

    /// 0 : démarré, ou déjà là ; sinon le code de l'échec (`tentacle_core.h`).
    ///
    /// Une base qui ne s'ouvre pas (2) se refait, une fois : sur une TV elle ne garde que ce qui se redemande. Sans cela, un
    /// fichier abîmé laisserait l'app sans moteur à chaque lancement.
    @objc func start(_ configJson: String,
                     resolver resolve: @escaping RCTPromiseResolveBlock,
                     rejecter reject: @escaping RCTPromiseRejectBlock) {
        var code = TentacleCore.shared.start(configJson: configJson)
        if code == Self.storageFailed {
            try? FileManager.default.removeItem(at: TentacleFolder.url())
            code = TentacleCore.shared.start(configJson: configJson)
        }
        resolve(code)
    }

    /// Une réponse, toujours : un refus en est une.
    @objc func dispatch(_ intentJson: String,
                        resolver resolve: @escaping RCTPromiseResolveBlock,
                        rejecter reject: @escaping RCTPromiseRejectBlock) {
        TentacleCore.shared.dispatch(intentJson) { json in resolve(json) }
    }

    /// Résolue quand les écritures déjà demandées par `Settings.set` sont faites : React Native les fait sur le fil
    /// principal, et une session relue avant montrerait celle d'avant.
    @objc func keysSettled(_ resolve: @escaping RCTPromiseResolveBlock,
                           rejecter reject: @escaping RCTPromiseRejectBlock) {
        DispatchQueue.main.async { resolve(nil) }
    }

    /// Le coffre du moteur vidé : l'app oublie ses comptes, ou vient d'être réinstallée (le trousseau survit à l'app).
    @objc func vaultClear(_ resolve: @escaping RCTPromiseResolveBlock,
                          rejecter reject: @escaping RCTPromiseRejectBlock) {
        do {
            try TentacleVault.clear()
            resolve(nil)
        } catch {
            reject("failed", "failed", nil)
        }
    }
}
