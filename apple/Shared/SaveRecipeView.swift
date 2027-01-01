import SwiftUI

struct SaveRecipeView: View {
  let model: SaveRecipeModel
  let retry: () -> Void
  let openRecipe: (URL) -> Void
  let openApp: () -> Void

  var body: some View {
    VStack(spacing: 12) {
      switch model.state {
      case .saving:
        ProgressView()
        Text("Saving recipe…")
      case .saved(let recipe):
        status("Saved", detail: recipe.name, image: "checkmark.circle.fill", color: .green)
        Button("View Recipe") {
          openRecipe(model.client.recipeURL(id: recipe.id))
        }
        .keyboardShortcut(.defaultAction)
      case .needsApp(let message):
        status("Not Saved", detail: message, image: "person.crop.circle", color: .secondary)
        Button("Open RecipeYak", action: openApp)
          .keyboardShortcut(.defaultAction)
      case .failed(let message):
        status(
          "Not Saved", detail: message, image: "exclamationmark.triangle.fill", color: .orange)
        Button("Try Again", action: retry)
          .keyboardShortcut(.defaultAction)
      }
    }
    .multilineTextAlignment(.center)
    .padding(20)
    .frame(width: 280)
    .frame(minHeight: 150)
  }

  private func status(_ title: String, detail: String, image: String, color: Color) -> some View {
    VStack(spacing: 6) {
      Image(systemName: image)
        .font(.largeTitle)
        .foregroundStyle(color)
        .accessibilityHidden(true)
      Text(title)
        .font(.headline)
      Text(detail)
        .foregroundStyle(.secondary)
        .lineLimit(4)
        .fixedSize(horizontal: false, vertical: true)
    }
  }
}
