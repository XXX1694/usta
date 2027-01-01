import AppKit

let owner = Int(CommandLine.arguments[1]) ?? 0
let end = Date().addingTimeInterval(60)
while Date() < end {
    let told = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for one in told where one[kCGWindowOwnerPID as String] as? Int == owner {
        let bounds = one[kCGWindowBounds as String] as? [String: Double] ?? [:]
        if (bounds["Width"] ?? 0) > 600, (one[kCGWindowAlpha as String] as? Double ?? 0) > 0 {
            print("SEEN \(Date().timeIntervalSince1970) \(Int(bounds["Width"]!))x\(Int(bounds["Height"]!))")
            NSRunningApplication(processIdentifier: pid_t(owner))?.activate(options: [.activateAllWindows])
            Thread.sleep(forTimeInterval: 0.5)
            let eyes = NSWorkspace.shared
            print("LESS transparency \(eyes.accessibilityDisplayShouldReduceTransparency)")
            print("LESS motion \(eyes.accessibilityDisplayShouldReduceMotion)")
            print("FRONT \(NSWorkspace.shared.frontmostApplication?.processIdentifier == pid_t(owner))")
            exit(0)
        }
    }
    usleep(4000)
}
exit(1)
