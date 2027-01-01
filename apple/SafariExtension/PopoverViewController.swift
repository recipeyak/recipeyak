import AppKit
import SafariServices
import SwiftUI

final class PopoverViewController: SFSafariExtensionViewController {
  static let shared = PopoverViewController()

  let capturer = PageCapturer()
  private let model = SaveRecipeModel()
  private var window: SFSafariWindow?

  override func loadView() {
    let view = NSHostingView(
      rootView: SaveRecipeView(
        model: model,
        retry: { [weak self] in self?.save() },
        openRecipe: { [weak self] url in
          self?.window?.openTab(with: url, makeActiveIfPossible: true)
          self?.dismissPopover()
        },
        openApp: { [weak self] in
          ContainingApp.open()
          self?.dismissPopover()
        }))
    view.sizingOptions = [.preferredContentSize]
    self.view = view
  }

  func show(in window: SFSafariWindow) {
    self.window = window
    save()
  }

  private func save() {
    guard let window else {
      return
    }
    Task {
      await model.save { try await capturer.capture(window) }
    }
  }
}
