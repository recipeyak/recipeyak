#if os(macOS)
  import AppKit

  enum ContainingApp {
    static func open() {
      let app = Bundle.main.bundleURL
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
      NSWorkspace.shared.openApplication(at: app, configuration: .init())
    }
  }
#endif
