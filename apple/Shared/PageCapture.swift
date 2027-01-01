import Foundation

nonisolated struct PageCapture: Equatable, Sendable {
  let url: String
  let html: String
}

nonisolated extension PageCapture {
  init?(_ values: [String: Any]?) {
    guard let url = values?["url"] as? String, let html = values?["html"] as? String else {
      return nil
    }
    self.init(url: url, html: html)
  }
}
