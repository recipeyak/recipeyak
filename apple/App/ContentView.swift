import SwiftUI

struct ContentView: View {
  let model: AppModel

  var body: some View {
    if let session = model.session {
      AccountView(model: model, session: session)
    } else {
      SignInView(model: model)
    }
  }
}
