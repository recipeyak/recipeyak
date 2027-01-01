import SwiftUI

struct SignInView: View {
  let model: AppModel
  @State private var email = ""
  @State private var password = ""

  private var canSignIn: Bool {
    !email.isEmpty && !password.isEmpty && !model.isSigningIn
  }

  var body: some View {
    Form {
      Section {
        TextField("Email", text: $email)
          .textContentType(.username)
          #if os(iOS)
            .keyboardType(.emailAddress)
            .textInputAutocapitalization(.never)
          #endif
          .autocorrectionDisabled()
        SecureField("Password", text: $password)
          .textContentType(.password)
      } header: {
        Text("Sign in to RecipeYak")
      } footer: {
        if let message = model.errorMessage {
          Text(message)
            .foregroundStyle(.red)
        }
      }
      Section {
        Button(action: signIn) {
          if model.isSigningIn {
            ProgressView()
              .controlSize(.small)
          } else {
            Text("Sign In")
          }
        }
        .keyboardShortcut(.defaultAction)
        .disabled(!canSignIn)
      }
      Section {
        Link("Create an Account", destination: model.client.baseURL.appending(path: "signup"))
        Link(
          "Forgot Password?",
          destination: model.client.baseURL.appending(path: "password-reset"))
      }
    }
    .formStyle(.grouped)
    .onSubmit(signIn)
  }

  private func signIn() {
    guard canSignIn else {
      return
    }
    Task {
      await model.logIn(email: email, password: password)
    }
  }
}
