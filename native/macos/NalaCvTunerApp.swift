// NALA-CV-tUnEr Native macOS Shell (Swift 6, AppKit + WKWebView + Native PDFKit Export)
// Zero Python, Zero Electron, Process-Boundary IPC to Pure Safe Rust `nala-cv-tuner-rs` on 127.0.0.1.

import AppKit
import Foundation
import Security
import WebKit

private struct LaunchConfig: Sendable {
    let port: UInt16
    let csrfToken: String
    let backendURL: URL
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate, WKNavigationDelegate {
    private var window: NSWindow!
    private var webView: WKWebView!
    private var backendProcess: Process?
    private let config: LaunchConfig

    override init() {
        var bytes = [UInt8](repeating: 0, count: 24)
        _ = SecRandomCopyBytes(kSecRandomDefault, bytes.count, &bytes)
        let token = bytes.map { String(format: "%02x", $0) }.joined()
        let port: UInt16 = 18740
        self.config = LaunchConfig(
            port: port,
            csrfToken: token,
            backendURL: URL(string: "http://127.0.0.1:\(port)/")!
        )
        super.init()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        startRustBackend()
        setupMenuBar()
        setupWindow()
        loadWhenReady(attemptsLeft: 40)
    }

    func applicationWillTerminate(_ notification: Notification) {
        if let proc = backendProcess, proc.isRunning {
            proc.terminate()
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    private func resolveRustBinary() -> URL? {
        if let bundled = Bundle.main.url(forAuxiliaryExecutable: "nala-cv-tuner-rs") {
            return bundled
        }
        let sibling = Bundle.main.bundleURL
            .deletingLastPathComponent()
            .appendingPathComponent("nala-cv-tuner-rs")
        if FileManager.default.isExecutableFile(atPath: sibling.path) {
            return sibling
        }
        let dev = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
            .appendingPathComponent("target/release/nala-cv-tuner-rs")
        if FileManager.default.isExecutableFile(atPath: dev.path) {
            return dev
        }
        return nil
    }

    private func startRustBackend() {
        guard let bin = resolveRustBinary() else {
            return
        }
        let proc = Process()
        proc.executableURL = bin
        proc.arguments = [
            "serve",
            "--host", "127.0.0.1",
            "--port", String(config.port),
            "--csrf", config.csrfToken
        ]
        proc.standardOutput = FileHandle.nullDevice
        proc.standardError = FileHandle.nullDevice
        do {
            try proc.run()
            self.backendProcess = proc
        } catch {
            NSLog("NALA-CV-tUnEr failed to launch Rust core: %@", error.localizedDescription)
        }
    }

    private func setupWindow() {
        let frame = NSRect(x: 0, y: 0, width: 1380, height: 880)
        window = NSWindow(
            contentRect: frame,
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = "NALA-CV-tUnEr v2.0.0-nala.6.6.6 · Swiss Precision Career Studio"
        window.titlebarAppearsTransparent = false
        window.appearance = NSAppearance(named: .darkAqua)
        window.minSize = NSSize(width: 960, height: 640)
        window.center()

        let webCfg = WKWebViewConfiguration()
        webCfg.preferences.setValue(true, forKey: "developerExtrasEnabled")
        webView = WKWebView(frame: frame, configuration: webCfg)
        webView.navigationDelegate = self
        webView.setValue(false, forKey: "drawsBackground")

        window.contentView = webView
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    private func setupMenuBar() {
        let mainMenu = NSMenu()
        let appMenuItem = NSMenuItem()
        mainMenu.addItem(appMenuItem)
        let appMenu = NSMenu()
        appMenu.addItem(withTitle: "Export Current View as PDF…", action: #selector(exportCurrentPdf), keyEquivalent: "p")
        appMenu.addItem(withTitle: "Open in Default Browser", action: #selector(openInBrowser), keyEquivalent: "b")
        appMenu.addItem(withTitle: "Reload Studio", action: #selector(reloadStudio), keyEquivalent: "r")
        appMenu.addItem(.separator())
        appMenu.addItem(withTitle: "Quit NALA-CV-tUnEr", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        appMenuItem.submenu = appMenu
        NSApp.mainMenu = mainMenu
    }

    @objc private func reloadStudio() {
        webView.load(URLRequest(url: config.backendURL))
    }

    @objc private func openInBrowser() {
        NSWorkspace.shared.open(config.backendURL)
    }

    @objc private func exportCurrentPdf() {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "NALA_CV_tUnEr_Export_2026.pdf"
        panel.allowedContentTypes = [.pdf]
        panel.beginSheetModal(for: window) { [weak self] resp in
            guard resp == .OK, let dst = panel.url, let self else { return }
            let pdfCfg = WKPDFConfiguration()
            self.webView.createPDF(configuration: pdfCfg) { result in
                if case .success(let data) = result {
                    try? data.write(to: dst, options: .atomic)
                }
            }
        }
    }

    private func loadWhenReady(attemptsLeft: Int) {
        let healthURL = URL(string: "http://127.0.0.1:\(config.port)/health")!
        var req = URLRequest(url: healthURL)
        req.timeoutInterval = 0.4
        URLSession.shared.dataTask(with: req) { [weak self] _, resp, _ in
            let ok = (resp as? HTTPURLResponse)?.statusCode == 200
            DispatchQueue.main.async {
                guard let self else { return }
                if ok {
                    self.webView.load(URLRequest(url: self.config.backendURL))
                } else if attemptsLeft > 0 {
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.12) {
                        self.loadWhenReady(attemptsLeft: attemptsLeft - 1)
                    }
                } else {
                    self.webView.loadHTMLString(
                        "<html><body style='background:#0b0e12;color:#f1f5f9;font-family:-apple-system;padding:40px;'><h2>NALA-CV-tUnEr Rust Core not reachable on 127.0.0.1:\(self.config.port)</h2><p>Ensure nala-cv-tuner-rs is bundled inside Contents/MacOS/.</p></body></html>",
                        baseURL: nil
                    )
                }
            }
        }.resume()
    }
}

@main
struct NalaCvTunerMain {
    @MainActor
    static func main() {
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        let delegate = AppDelegate()
        app.delegate = delegate
        app.run()
    }
}
