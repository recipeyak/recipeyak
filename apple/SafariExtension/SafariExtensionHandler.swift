import SafariServices

nonisolated final class SafariExtensionHandler: SFSafariExtensionHandler {
  override func popoverViewController() -> SFSafariExtensionViewController {
    MainActor.assumeIsolated { PopoverViewController.shared }
  }

  override func popoverWillShow(in window: SFSafariWindow) {
    nonisolated(unsafe) let window = window
    Task { @MainActor in
      PopoverViewController.shared.show(in: window)
    }
  }

  override func messageReceived(
    withName messageName: String, from page: SFSafariPage, userInfo: [String: Any]?
  ) {
    guard messageName == "captured", let id = userInfo?["id"] as? String else {
      return
    }
    let capture = PageCapture(userInfo)
    Task { @MainActor in
      PopoverViewController.shared.capturer.finish(id, with: capture)
    }
  }
}
