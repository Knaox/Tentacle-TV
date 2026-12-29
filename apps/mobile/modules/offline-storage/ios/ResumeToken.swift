import Foundation

/// Le jeton de reprise d'iOS embarque la DEMANDE d'origine, règle des données mobiles comprise : une tâche reprise la
/// garde, quoi qu'on demande ensuite. « Wi-Fi seulement » changé entre-temps (ou un jeton d'avant la 1.55, qui permet
/// tout) se récrit donc ici, sans perdre un octet reçu.
///
/// `nil` : ce jeton ne se laisse pas lire. L'appelant repart alors de zéro : la règle passe avant l'avance.
/// ⚠️ La demande porte le jeton de session : rien ne s'en journalise.
enum ResumeToken {
  private static let requestKeys = ["NSURLSessionResumeCurrentRequest", "NSURLSessionResumeOriginalRequest"]
  private static let plain: [AnyClass] = [
    NSDictionary.self, NSArray.self, NSString.self, NSNumber.self, NSData.self, NSDate.self, NSURL.self,
  ]

  static func with(cellular: Bool, _ token: Data) -> Data? {
    guard let root = rootKey(of: token), var fields = read(token, plain, root) as? [String: Any] else { return nil }
    var changed = false
    for key in requestKeys {
      guard let packed = fields[key] as? Data else { continue }
      guard let inner = rootKey(of: packed),
            let request = (read(packed, [NSURLRequest.self], inner) as? NSURLRequest)?.mutableCopy() as? NSMutableURLRequest
      else { return nil }
      if request.allowsCellularAccess == cellular { continue }
      request.allowsCellularAccess = cellular
      fields[key] = write(request, inner)
      changed = true
    }
    return changed ? write(fields as NSDictionary, root) : token
  }

  private static func rootKey(of data: Data) -> String? {
    let archive = (try? PropertyListSerialization.propertyList(from: data, format: nil)) as? [String: Any]
    return (archive?["$top"] as? [String: Any])?.keys.first
  }

  private static func read(_ data: Data, _ classes: [AnyClass], _ key: String) -> Any? {
    guard let archive = try? NSKeyedUnarchiver(forReadingFrom: data) else { return nil }
    defer { archive.finishDecoding() }
    return archive.decodeObject(of: classes, forKey: key)
  }

  private static func write(_ object: Any, _ key: String) -> Data {
    let archive = NSKeyedArchiver(requiringSecureCoding: true)
    archive.encode(object, forKey: key)
    archive.finishEncoding()
    return archive.encodedData
  }
}
