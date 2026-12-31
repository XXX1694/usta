import AppKit

let owner = Int(CommandLine.arguments[1]) ?? 0
let end = Date().addingTimeInterval(60)
while Date() < end {
    let told = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for one in told where one[kCGWindowOwnerPID as String] as? Int == owner {
        let bounds = one[kCGWindowBounds as String] as? [String: Double] ?? [:]
        if (bounds["Width"] ?? 0) > 600, (one[kCGWindowAlpha as String] as? Double ?? 0) > 0 {
            print("SEEN \(Date().timeIntervalSince1970) \(Int(bounds["Width"]!))x\(Int(bounds["Height"]!))")
            exit(0)
        }
    }
    usleep(4000)
}
exit(1)
