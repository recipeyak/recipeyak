import { Selection, TextEditorRevealType, Uri, window, workspace } from "vscode"

import { exec } from "./exec"
import { TYPESCRIPT_FUNCTION_DEF } from "./regex"
import { upperFirst } from "./textUtils"

export const findAPIImplementationCommand = {
  name: "recipeyak-dev.findAPIImplementation",
  callback: async () => {
    const editor = window.activeTextEditor
    if (!editor) {
      await window.showErrorMessage("No editor found")
      return
    }
    const text = editor.document.getText()
    const match = text.match(TYPESCRIPT_FUNCTION_DEF)
    if (match?.[1]) {
      const functionName = match[1]
      const rootUri = workspace.workspaceFolders?.[0]?.uri
      if (!rootUri) {
        await window.showErrorMessage("No workspace folder found")
        return
      }
      const cwd = Uri.joinPath(rootUri, "backend-rs/src").fsPath
      const operationId = upperFirst(functionName)
      const res = await exec(
        "/opt/homebrew/bin/rg",
        [
          "--files-with-matches",
          "--fixed-strings",
          `operation_id = "${operationId}"`,
          cwd,
        ],
        { cwd },
      )
      const document = await workspace.openTextDocument(res.stdout.trim())
      const implText = document.getText()
      const offset = implText.search(/^pub async fn /m)
      if (offset === -1) {
        await window.showErrorMessage(
          "Couldn't find API endpoint definition in file",
        )
        return
      }
      const line = document.lineAt(document.positionAt(offset).line).range
      await window.showTextDocument(document)
      if (!window.activeTextEditor) {
        return
      }
      window.activeTextEditor.revealRange(line, TextEditorRevealType.InCenter)
      window.activeTextEditor.selection = new Selection(line.start, line.start)
    }
  },
} as const
