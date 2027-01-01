import SwiftUI

#if os(macOS)
  import SafariServices
#endif

struct AccountView: View {
  let model: AppModel
  let session: Session

  private var teams: [Team] {
    model.teams.isEmpty ? [session.team].compactMap(\.self) : model.teams
  }

  var body: some View {
    Form {
      Section {
        LabeledContent("Account", value: session.email)
        Picker("Save recipes to", selection: selection) {
          if session.team == nil {
            Text("No team").tag(Team?.none)
          }
          ForEach(teams) { team in
            Text(team.name).tag(Team?.some(team))
          }
        }
      } footer: {
        if let message = model.errorMessage {
          Text(message)
            .foregroundStyle(.red)
        }
      }
      #if os(macOS)
        Section("Safari") {
          Text("Turn on the extension, then click its toolbar button on a recipe to save it.")
          Button("Open Safari Settings", action: openSafariSettings)
        }
      #endif
      Section {
        Button("Sign Out", role: .destructive) {
          Task { await model.logOut() }
        }
      }
    }
    .formStyle(.grouped)
    .task { await model.refreshTeams() }
  }

  private var selection: Binding<Team?> {
    Binding {
      session.team
    } set: { team in
      model.select(team)
    }
  }

  #if os(macOS)
    private func openSafariSettings() {
      Task {
        do {
          try await SFSafariApplication.showPreferencesForExtension(
            withIdentifier: "com.recipeyak.app.safari")
        } catch {
          model.errorMessage = error.localizedDescription
        }
      }
    }
  #endif
}
