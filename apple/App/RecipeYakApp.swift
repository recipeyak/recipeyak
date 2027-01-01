import SwiftUI

@main
struct RecipeYakApp: App {
  @State private var model = AppModel()

  var body: some Scene {
    #if os(macOS)
      Window("RecipeYak", id: "main") {
        ContentView(model: model)
          .frame(width: 420)
          .fixedSize()
      }
      .windowResizability(.contentSize)
    #else
      WindowGroup {
        ContentView(model: model)
      }
    #endif
  }
}
