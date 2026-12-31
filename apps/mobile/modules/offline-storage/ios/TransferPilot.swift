import Foundation
import TentacleCoreNative

/// LE PILOTE des transferts sur iPhone : le moteur demande (`offline/transfer`, `signal`, `finalize`), le
/// système exécute, et le moteur apprend ce qui s'est passé (`driver…`, `finalized`). Le JavaScript n'y est
/// pour rien : il peut dormir, ou n'être pas encore là.
///
/// La session d'arrière-plan appartient au SYSTÈME : ses tâches vont au bout l'app suspendue, et survivent
/// à une app tuée par lui. Deux conséquences, tenues ici :
/// - à la relance, une demande pour un `.part` déjà en route ADOPTE la tâche au lieu d'en lancer une autre ;
/// - une tâche finie avant que le moteur soit ouvert laisse son verdict sur le disque (`<part>.done`), rendu
///   dès qu'il redemande ce fichier.
///
/// « Wi-Fi seulement » voyage AVEC la tâche (`cellular`) : app endormie, personne d'autre ne pourrait l'arrêter
/// quand le téléphone quitte le Wi-Fi. La règle change en route : la même tâche se remet, avec ce qu'elle a reçu.
///
/// Aucune politique : ni relance, ni taille attendue, ni statut. ⚠️ Une demande porte le JETON : rien ne la
/// journalise, et seule la session du système la garde.
final class TransferPilot: NSObject {
  static let shared = TransferPilot()

  static let sessionIdentifier = "com.tentacle.mobile.offline-transfers"
  /// Au plus un relevé d'octets par fichier et par quart de seconde.
  private static let reportEvery: TimeInterval = 0.25

  /// Un transfert demandé par le moteur, tant qu'il n'a pas rendu sa fin.
  private struct Flight {
    let part: TransferPart
    /// La demande du moteur, telle qu'elle repart si iOS n'a rien laissé à reprendre.
    var call: URLRequest?
    var task: URLSessionDownloadTask?
    var paused = false
    var canceled = false
    /// Arrêtée pour repartir aussitôt sous l'autre règle des données mobiles : ce n'est pas une fin.
    var changing = false
    var lastReport = Date.distantPast
    var bytes: Int64
    var total: Int64 = 0
  }

  private let queue = DispatchQueue(label: "tv.tentacle.offline.pilot")
  private lazy var delegateQueue: OperationQueue = {
    let operations = OperationQueue()
    operations.underlyingQueue = queue
    operations.maxConcurrentOperationCount = 1
    return operations
  }()
  private lazy var session: URLSession = {
    let configuration = URLSessionConfiguration.background(withIdentifier: Self.sessionIdentifier)
    configuration.sessionSendsLaunchEvents = true
    configuration.isDiscretionary = false
    configuration.httpMaximumConnectionsPerHost = 4
    configuration.urlCache = nil
    configuration.httpCookieStorage = nil
    return URLSession(configuration: configuration, delegate: self, delegateQueue: delegateQueue)
  }()
  private var subscription: TentacleCoreSubscription?
  private var flights: [Int64: Flight] = [:]
  /// Ce que le système a livré : à rendre une fois ses évènements vus.
  private var wakeUps: [() -> Void] = []

  /// Écoute le moteur. Sans effet la seconde fois. À appeler avant l'ouverture du hors ligne : ses
  /// premières demandes ne se perdent pas.
  func listen() {
    queue.sync {
      guard subscription == nil else { return }
      subscription = TentacleCore.shared.addListener(domain: "offline") { [weak self] json in
        self?.queue.async { self?.hear(json) }
      }
      _ = session
    }
  }

  /// Le système réveille l'app pour cette session : `done` lui rend la main.
  func wake(identifier: String, done: @escaping () -> Void) -> Bool {
    guard identifier == Self.sessionIdentifier else { return false }
    queue.async { self.wakeUps.append(done) }
    listen()
    return true
  }

  // MARK: - Ce que le moteur demande

  private func hear(_ json: String) {
    guard let event = EngineMessage(json), let fileId = event.int("fileId") else { return }
    switch event.type {
    case "transfer":
      guard let request = event.object("request"), let part = TransferPart(request["partPath"] as? String) else { return }
      begin(fileId, part: part, request: request)
    case "signal":
      guard let flags = event.object("flags") else { return }
      stop(fileId, pause: flags["pause"] as? Bool ?? false, cancel: flags["cancel"] as? Bool ?? false)
    case "cellular":
      change(fileId, cellular: event.flag("allowed"))
    case "finalize":
      guard let source = TransferPart(event.text("path")), let target = TransferPart(event.text("remuxed")) else { return }
      LightFinalizer.remux(source.url, to: target.url) { verdict in
        EngineMessage.send(["type": "finalized", "fileId": fileId, "verdict": verdict])
      }
    default:
      return
    }
  }

  private func begin(_ fileId: Int64, part: TransferPart, request: [String: Any]) {
    let resumeFrom = (request["resumeFrom"] as? NSNumber)?.int64Value ?? 0
    flights[fileId] = Flight(part: part, bytes: resumeFrom)
    if request["forgetResumeState"] as? Bool == true { part.forget() }
    // Allée au bout pendant que le moteur n'était pas là.
    if let verdict = part.takeVerdict() {
      return end(fileId, outcome: verdict)
    }
    guard let address = request["url"] as? String, let url = URL(string: address) else {
      return end(fileId, outcome: ["kind": "threw"])
    }
    var call = URLRequest(url: url)
    for (name, value) in request["headers"] as? [String: String] ?? [:] { call.setValue(value, forHTTPHeaderField: name) }
    call.allowsCellularAccess = request["cellular"] as? Bool ?? true
    flights[fileId]?.call = call
    session.getAllTasks { [weak self] tasks in
      self?.queue.async { self?.launch(fileId, among: tasks) }
    }
  }

  private func launch(_ fileId: Int64, among tasks: [URLSessionTask]) {
    // Arrêté pendant qu'on regardait ce qui tourne.
    guard var flight = flights[fileId], let call = flight.call, !flight.paused, !flight.canceled else { return finishStopped(fileId) }
    let (part, cellular) = (flight.part, call.allowsCellularAccess)
    let running = tasks.compactMap { $0 as? URLSessionDownloadTask }.filter { $0.taskDescription == part.name && $0.state != .canceling }
    let task: URLSessionDownloadTask
    if let adopted = running.first(where: { $0.state == .running || $0.state == .suspended }) {
      task = adopted
      // Remise par un lancement d'avant, sous l'autre règle (toujours permise avant la 1.55) : elle change.
      flight.changing = Self.mustChange(adopted, to: cellular)
    } else if let resume = part.takeResumeData().flatMap({ ResumeToken.with(cellular: cellular, $0) }) {
      task = session.downloadTask(withResumeData: resume)
    } else {
      task = session.downloadTask(with: call)
    }
    task.taskDescription = part.name
    flight.task = task
    flights[fileId] = flight
    if flight.changing { return task.cancel(byProducingResumeData: { _ in }) }
    task.resume()
    OfflineLog.write("transferts", "tâche \(task.taskIdentifier) en route, données mobiles : \(Self.cellular(of: task) ? "permises" : "jamais")")
  }

  private static func cellular(of task: URLSessionTask) -> Bool {
    (task.originalRequest ?? task.currentRequest)?.allowsCellularAccess ?? true
  }

  /// Interdire les données mobiles passe avant l'avance. Les permettre, non : une réponse qui ne se reprend pas (un
  /// transcodage tiré en direct d'un vieux serveur) repartirait de zéro pour un droit dont elle n'a peut-être pas besoin.
  private static func mustChange(_ task: URLSessionTask, to cellular: Bool) -> Bool {
    guard Self.cellular(of: task) != cellular else { return false }
    guard cellular, task.countOfBytesReceived > 0, let answer = task.response as? HTTPURLResponse else { return true }
    let resumable = answer.value(forHTTPHeaderField: "Accept-Ranges") == "bytes"
    return resumable && ["ETag", "Last-Modified"].contains { answer.value(forHTTPHeaderField: $0) != nil }
  }

  /// La règle des données mobiles a changé. Une tâche déjà remise garde la sienne : elle s'arrête, et repart d'où
  /// elle en était (`didCompleteWithError`). Le moteur n'en sait rien : pour lui, le transfert ne s'est pas arrêté.
  private func change(_ fileId: Int64, cellular: Bool) {
    guard var flight = flights[fileId], flight.call?.allowsCellularAccess != cellular else { return }
    flight.call?.allowsCellularAccess = cellular
    let must = flight.task.map { Self.mustChange($0, to: cellular) } ?? false
    let stops = must && !flight.changing && !flight.paused && !flight.canceled
    if stops { flight.changing = true }
    flights[fileId] = flight
    if stops { flight.task?.cancel(byProducingResumeData: { _ in }) }
  }

  private func stop(_ fileId: Int64, pause: Bool, cancel: Bool) {
    guard var flight = flights[fileId] else { return }
    flight.paused = pause
    flight.canceled = cancel
    flights[fileId] = flight
    guard pause || cancel, let task = flight.task else { return }
    if cancel {
      task.cancel()
    } else {
      // Le jeton de reprise revient aussi dans l'erreur de la tâche : c'est là qu'il est rangé.
      task.cancel(byProducingResumeData: { _ in })
    }
  }

  // MARK: - Ce que le moteur apprend

  /// Un transfert arrêté avant même d'être parti.
  private func finishStopped(_ fileId: Int64) {
    guard let flight = flights[fileId] else { return }
    end(fileId, outcome: flight.canceled ? ["kind": "canceled"] : ["kind": "paused", "bytesKnown": flight.bytes])
  }

  private func end(_ fileId: Int64, outcome: [String: Any]) {
    flights[fileId] = nil
    EngineMessage.send(["type": "driverOutcome", "fileId": fileId, "outcome": outcome])
  }

  private func fileId(of task: URLSessionTask) -> Int64? {
    flights.first { $0.value.task?.taskIdentifier == task.taskIdentifier }?.key
  }
}

extension TransferPilot: URLSessionDownloadDelegate {
  func urlSession(
    _ session: URLSession, downloadTask: URLSessionDownloadTask,
    didWriteData _: Int64, totalBytesWritten: Int64, totalBytesExpectedToWrite: Int64
  ) {
    guard let fileId = fileId(of: downloadTask), var flight = flights[fileId] else { return }
    // Une réponse de refus a aussi un corps : il ne compte pas.
    guard TransferPart.accepts((downloadTask.response as? HTTPURLResponse)?.statusCode) else { return }
    flight.bytes = totalBytesWritten
    if totalBytesExpectedToWrite > 0, totalBytesExpectedToWrite != flight.total {
      flight.total = totalBytesExpectedToWrite
      EngineMessage.send(["type": "driverTotal", "fileId": fileId, "totalBytes": totalBytesExpectedToWrite])
    }
    let now = Date()
    if now.timeIntervalSince(flight.lastReport) >= Self.reportEvery {
      flight.lastReport = now
      EngineMessage.send(["type": "driverBytes", "fileId": fileId, "bytes": totalBytesWritten])
    }
    flights[fileId] = flight
  }

  func urlSession(_ session: URLSession, downloadTask: URLSessionDownloadTask, didFinishDownloadingTo location: URL) {
    // Le fichier du système ne vit que le temps de cet appel : il est rangé AVANT de rendre la main.
    guard let part = TransferPart(name: downloadTask.taskDescription) else { return }
    part.settle(downloadTask.response as? HTTPURLResponse, from: location)
  }

  func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
    guard let part = TransferPart(name: task.taskDescription) else { return }
    let fileId = fileId(of: task)
    let flight = fileId.flatMap { flights[$0] }
    guard let error = error as NSError? else {
      // Sans personne qui l'attende, le verdict reste sur le disque : la prochaine demande le trouvera.
      if let fileId, let verdict = part.takeVerdict() { end(fileId, outcome: verdict) }
      return
    }
    if let data = error.userInfo[NSURLSessionDownloadTaskResumeData] as? Data, flight?.canceled != true {
      part.keep(resumeData: data)
    }
    guard let fileId, let flight else { return }
    if flight.canceled {
      part.forget()
      return end(fileId, outcome: ["kind": "canceled"])
    }
    if flight.paused { return end(fileId, outcome: ["kind": "paused", "bytesKnown": flight.bytes]) }
    if flight.changing {
      flights[fileId]?.changing = false
      flights[fileId]?.task = nil
      return launch(fileId, among: [])
    }
    let cause = TransferPart.isDiskFull(error) ? "disk-full" : "network"
    end(fileId, outcome: ["kind": "failed", "cause": cause, "bytesKnown": flight.bytes])
  }

  func urlSessionDidFinishEvents(forBackgroundURLSession _: URLSession) {
    let waiting = wakeUps
    wakeUps.removeAll()
    guard !waiting.isEmpty else { return }
    // Le temps que le moteur voie ces fins et remette la suite, sous les trente secondes d'iOS.
    queue.asyncAfter(deadline: .now() + PushWake.windowSeconds) {
      DispatchQueue.main.async { waiting.forEach { $0() } }
    }
  }
}
