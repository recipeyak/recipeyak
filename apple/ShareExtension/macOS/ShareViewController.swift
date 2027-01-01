import AppKit
import SwiftUI

@objc(ShareViewController)
final class ShareViewController: NSViewController {
  private let model = SaveRecipeModel()

  override func loadView() {
    let view = NSHostingView(
      rootView: VStack(spacing: 0) {
        SaveRecipeView(
          model: model,
          retry: { [weak self] in self?.save() },
          openRecipe: { [weak self] url in
            NSWorkspace.shared.open(url)
            self?.finish()
          },
          openApp: { [weak self] in
            ContainingApp.open()
            self?.finish()
          })
        Button("Close") { [weak self] in self?.finish() }
          .keyboardShortcut(.cancelAction)
          .padding(.bottom, 20)
      })
    view.sizingOptions = [.preferredContentSize]
    self.view = view
  }

  override func viewDidLoad() {
    super.viewDidLoad()
    save()
  }

  private func save() {
    Task {
      await model.save { try await SharedPage.load(from: extensionContext) }
    }
  }

  private func finish() {
    extensionContext?.completeRequest(returningItems: nil)
  }
}
