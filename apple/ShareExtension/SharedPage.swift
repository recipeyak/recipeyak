import Foundation
import UniformTypeIdentifiers

enum SharedPage {
  static func load(from context: NSExtensionContext?) async throws -> PageCapture {
    let items = context?.inputItems as? [NSExtensionItem] ?? []
    let type = UTType.propertyList.identifier
    for provider in items.flatMap({ $0.attachments ?? [] })
    where provider.hasItemConformingToTypeIdentifier(type) {
      let item = try await provider.loadItem(forTypeIdentifier: type) as? [String: Any]
      let results = item?[NSExtensionJavaScriptPreprocessingResultsKey] as? [String: Any]
      if let page = PageCapture(results) {
        return page
      }
    }
    throw SaveError.pageUnavailable
  }
}
