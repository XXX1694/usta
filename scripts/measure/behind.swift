import AppKit

let arguments = CommandLine.arguments
let lasts = arguments.count > 1 ? Double(arguments[1]) ?? 10 : 10
let application = NSApplication.shared
application.setActivationPolicy(.accessory)

final class Moving: NSView {
    var last: CFTimeInterval = 0
    var gaps: [Double] = []
    var link: CADisplayLink?
    let bars = (0..<12).map { _ in CALayer() }

    func begins() {
        wantsLayer = true
        layer?.backgroundColor = NSColor.systemIndigo.cgColor
        for (at, bar) in bars.enumerated() {
            bar.backgroundColor = NSColor(hue: CGFloat(at) / 12, saturation: 0.8, brightness: 1, alpha: 1).cgColor
            layer?.addSublayer(bar)
        }
        link = displayLink(target: self, selector: #selector(steps))
        link?.add(to: .main, forMode: .common)
    }

    @objc func steps(_ link: CADisplayLink) {
        if last > 0 { gaps.append((link.timestamp - last) * 1000) }
        last = link.timestamp
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for (at, bar) in bars.enumerated() {
            let share = (link.timestamp / 3 + Double(at) / 12).truncatingRemainder(dividingBy: 1)
            bar.frame = CGRect(x: bounds.width * share - 80, y: 0, width: 120, height: bounds.height)
        }
        CATransaction.commit()
    }
}

guard let screen = NSScreen.main else { exit(1) }
let window = NSWindow(contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
let moving = Moving(frame: screen.frame)
window.contentView = moving
window.orderBack(nil)
moving.begins()
DispatchQueue.main.asyncAfter(deadline: .now() + lasts) {
    let gaps = moving.gaps.sorted()
    let at = { (share: Double) in gaps.isEmpty ? 0 : gaps[Int(Double(gaps.count - 1) * share)] }
    let seen = String(format: "%.0f %.1f %.1f %.1f", Double(gaps.count) / lasts, at(0.5), at(0.95), at(1))
    print("BEHIND \(seen) \(Int(screen.frame.width))x\(Int(screen.frame.height))@\(screen.backingScaleFactor)")
    exit(0)
}
application.run()
