import CoreGraphics
import Foundation

let targetPid = CommandLine.arguments.dropFirst().first.flatMap(Int.init)
let matches = (CGWindowListCopyWindowInfo([.optionOnScreenOnly,.excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []).filter {
    ($0[kCGWindowOwnerName as String] as? String ?? "").localizedCaseInsensitiveContains("openyourdesign") &&
    ($0[kCGWindowLayer as String] as? Int) == 0 &&
    (targetPid == nil || $0[kCGWindowOwnerPID as String] as? Int == targetPid)
}
for match in matches {
    let id = match[kCGWindowNumber as String] as? Int ?? 0
    let bounds = match[kCGWindowBounds as String] as? [String: Any] ?? [:]
    guard let width = bounds["Width"] as? Int, width > 400 else { continue }
    print("\(id) \(bounds["X"] ?? 0) \(bounds["Y"] ?? 0) \(width) \(bounds["Height"] ?? 0)")
}
