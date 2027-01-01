import Foundation
import SafariServices

final class PageCapturer {
  private var pending: [String: CheckedContinuation<PageCapture, any Error>] = [:]

  func capture(_ window: SFSafariWindow) async throws -> PageCapture {
    let id = UUID().uuidString
    return try await withCheckedThrowingContinuation { continuation in
      pending[id] = continuation
      Task {
        try? await Task.sleep(for: .seconds(5))
        finish(id, with: nil)
      }
      window.getActiveTab { tab in
        tab?.getActivePage { page in
          page?.dispatchMessageToScript(withName: "capture", userInfo: ["id": id])
        }
      }
    }
  }

  func finish(_ id: String, with page: PageCapture?) {
    guard let continuation = pending.removeValue(forKey: id) else {
      return
    }
    if let page {
      continuation.resume(returning: page)
    } else {
      continuation.resume(throwing: SaveError.pageUnavailable)
    }
  }
}
