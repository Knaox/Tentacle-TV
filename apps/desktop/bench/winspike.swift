// Repère les images TRANSITOIRES d'un enregistrement `winrec` : une image qui s'écarte de ses deux
// voisines alors que ses voisines se ressemblent (un fantôme d'une ou deux trames), par opposition à
// une animation, qui change dans un seul sens.
//
//   swiftc -O apps/desktop/bench/winspike.swift -o /tmp/winspike
//   /tmp/winspike <dossier winrec> [seuil 0.35] [écart minimal 2.0]
//   /tmp/winspike <dossier winrec> ref <écart> [x,y,l,h] : chaque image contre la PREMIÈRE, sur une
//   zone qui ne doit jamais changer (l'avatar de l'en-tête) — l'image entière, ou la zone donnée
//   en points de l'enregistrement (échelle 2).
//
// Pour chaque image i : a = d(i-1, i), b = d(i, i+1), c = d(i-1, i+1) (écart moyen absolu en niveaux
// de gris, sur une vignette 1/8) ; transitoire si min(a, b) ≥ écart minimal et c < seuil × (a + b) / 2.
// Écrit une ligne par image suspecte : `n a b c` ; puis le total.
import CoreGraphics
import Foundation
import ImageIO

let args = CommandLine.arguments
guard args.count >= 2 else { print("usage : winspike <dossier> [seuil] [écart]"); exit(2) }
let folder = URL(fileURLWithPath: args[1])
let reference = args.count > 2 && args[2] == "ref"
let ratio = args.count > 2 ? Double(args[2]) ?? 0.35 : 0.35
let floorGap = args.count > 3 ? Double(args[3]) ?? 2.0 : 2.0
// La zone : 4e argument du mode `ref`, ou `WINSPIKE_ZONE=x,y,l,h` (les deux modes : une modale qui voile
// toute la fenêtre n'est pas un fantôme, mais une zone qui ne change qu'une trame en est un).
let zoneText = reference && args.count > 4 ? args[4] : ProcessInfo.processInfo.environment["WINSPIKE_ZONE"]
let zone: CGRect? = zoneText.flatMap { text in
    let v = text.split(separator: ",").compactMap { Double($0) }
    // Pixels par point de l'enregistrement : 2 (Retina), 1 avec `WINREC_HALF=1` (`WINSPIKE_SCALE=1`).
    let k = Double(ProcessInfo.processInfo.environment["WINSPIKE_SCALE"] ?? "") ?? 2
    return v.count == 4 ? CGRect(x: v[0] * k, y: v[1] * k, width: v[2] * k, height: v[3] * k) : nil
}

// Une zone se compare à pleine résolution ; une fenêtre entière, en vignette.
let divisor = reference || zoneText != nil ? 1 : Int(ProcessInfo.processInfo.environment["WINSPIKE_DIV"] ?? "") ?? 8

func thumb(_ url: URL) -> [UInt8]? {
    guard let source = CGImageSourceCreateWithURL(url as CFURL, nil),
          let full = CGImageSourceCreateImageAtIndex(source, 0, nil),
          let image = zone.map({ full.cropping(to: $0) }) ?? full else { return nil }
    let w = max(1, image.width / divisor), h = max(1, image.height / divisor)
    var pixels = [UInt8](repeating: 0, count: w * h)
    guard let ctx = CGContext(data: &pixels, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w,
                              space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue) else { return nil }
    ctx.interpolationQuality = .medium
    ctx.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
    return pixels
}

func distance(_ a: [UInt8], _ b: [UInt8]) -> Double {
    guard a.count == b.count, !a.isEmpty else { return 999 }
    var sum = 0
    for i in 0..<a.count { sum += abs(Int(a[i]) - Int(b[i])) }
    return Double(sum) / Double(a.count)
}

let names = (try? FileManager.default.contentsOfDirectory(atPath: folder.path))?
    .filter { $0.hasSuffix(".png") && !$0.hasPrefix(".") }.sorted() ?? []
let frames = names.map { thumb(folder.appendingPathComponent($0)) }
var suspects = 0
if reference, let first = frames.first ?? nil {
    for (i, frame) in frames.enumerated() {
        guard let frame else { continue }
        let d = distance(first, frame)
        if d >= floorGap {
            suspects += 1
            print("\(names[i]) \(String(format: "%.2f", d))")
        }
    }
    print("écarts : \(suspects) sur \(frames.count) images")
    exit(0)
}
if frames.count >= 3 {
    for i in 1..<(frames.count - 1) {
        guard let p = frames[i - 1], let x = frames[i], let n = frames[i + 1] else { continue }
        let a = distance(p, x), b = distance(x, n), c = distance(p, n)
        if min(a, b) >= floorGap && c < ratio * (a + b) / 2 {
            suspects += 1
            print("\(names[i]) \(String(format: "%.2f %.2f %.2f", a, b, c))")
        }
    }
}
print("transitoires : \(suspects) sur \(frames.count) images")
