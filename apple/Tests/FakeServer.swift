import Foundation
import Synchronization

nonisolated struct FakeResponse: Sendable {
  var status = 200
  var headers: [String: String] = [:]
  var body: String
}

nonisolated struct FakeServer: Sendable {
  typealias Handler = @Sendable (URLRequest, Data) -> FakeResponse

  let client: APIClient

  init(_ handler: @escaping Handler) {
    let host = "\(UUID().uuidString.lowercased()).test"
    FakeProtocol.handlers.withLock { $0[host] = handler }
    client = APIClient(
      baseURL: URL(string: "https://\(host)")!, protocolClasses: [FakeProtocol.self])
  }
}

nonisolated final class FakeProtocol: URLProtocol {
  static let handlers = Mutex<[String: FakeServer.Handler]>([:])

  override class func canInit(with request: URLRequest) -> Bool { true }

  override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

  override func startLoading() {
    guard let url = request.url, let host = url.host(),
      let handler = Self.handlers.withLock({ $0[host] })
    else {
      client?.urlProtocol(self, didFailWithError: URLError(.cannotFindHost))
      return
    }
    let response = handler(request, request.httpBodyStream.map(Self.read) ?? Data())
    client?.urlProtocol(
      self,
      didReceive: HTTPURLResponse(
        url: url, statusCode: response.status, httpVersion: nil, headerFields: response.headers)!,
      cacheStoragePolicy: .notAllowed)
    client?.urlProtocol(self, didLoad: Data(response.body.utf8))
    client?.urlProtocolDidFinishLoading(self)
  }

  override func stopLoading() {}

  private static func read(_ stream: InputStream) -> Data {
    stream.open()
    defer { stream.close() }
    var data = Data()
    var buffer = [UInt8](repeating: 0, count: 4096)
    while true {
      let count = stream.read(&buffer, maxLength: buffer.count)
      guard count > 0 else {
        return data
      }
      data.append(contentsOf: buffer[..<count])
    }
  }
}

nonisolated final class FakeSessionStore: SessionStore {
  private let session: Mutex<Session?>

  init(_ session: Session? = nil) {
    self.session = Mutex(session)
  }

  func load() -> Session? { session.withLock { $0 } }
  func save(_ session: Session) { self.session.withLock { $0 = session } }
  func delete() { session.withLock { $0 = nil } }
}
