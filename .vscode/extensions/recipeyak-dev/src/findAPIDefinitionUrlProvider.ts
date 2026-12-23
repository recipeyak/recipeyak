import {
  CancellationToken,
  Definition,
  DefinitionProvider,
  Disposable,
  LocationLink,
  Position,
  ProviderResult,
  Range,
  TextDocument,
  Uri,
  window,
  workspace,
} from "vscode"

import { exec } from "./exec"

const JS_URL = /^ +url: "(.*)",\s+method: "(\S+)",$/m

// #[utoipa::path(
//     post,
//     path = "/api/v1/auth/login/",

function rgEscape(text: string) {
  return text.replaceAll("{", String.raw`\{`).replaceAll("}", String.raw`\}`)
}

async function findRustUrlLocation(
  jsPath: string,
  method: string,
  cwd: string,
  signal: AbortSignal,
) {
  const regex = String.raw`^ +${method},\n +path = "${rgEscape(jsPath)}",`
  const res = await exec(
    "/opt/homebrew/bin/rg",
    ["--json", "--multiline", regex, cwd],
    { signal, cwd },
  )
  const lines = res.stdout.split("\n")
  for (const line of lines) {
    if (line.length > 0) {
      // eslint-disable-next-line @typescript-eslint/no-unsafe-assignment
      const parsedLine:
        | {
            type: "match"
            data: {
              path: { text: string }
              line_number: number
              lines: { text: string }
            }
          }
        | { type: "summary" | "context" } = JSON.parse(line)
      if (parsedLine.type === "match") {
        const fileUri = parsedLine.data.path.text
        // 1-indexed, and the path is on the line after the method
        const lineNumber = parsedLine.data.line_number
        const uri = Uri.file(fileUri)
        const line = parsedLine.data.lines.text.split("\n")[1]
        return { uri, lineNumber, line }
      }
    }
  }
}

export class FindAPIDefinitionUrlProvider implements DefinitionProvider {
  constructor(private disposables: Disposable[]) {}
  provideDefinition(
    document: TextDocument,
    position: Position,
    token: CancellationToken,
  ): ProviderResult<Definition | LocationLink[]> {
    const line =
      document.lineAt(position.line).text +
      document.lineAt(position.line + 1).text
    const matches = line.match(JS_URL)
    if (matches?.[1] && matches?.[2]) {
      const jsPath = matches[1]
      const method = matches[2]

      // If the cursor is on the line, but outside the range of the URL string,
      // we return early.
      const startOfJsPath = line.indexOf(jsPath)
      const startValidPosition = startOfJsPath - 1
      const endValidPosition = startOfJsPath + jsPath.length + 1
      if (
        position.character < startValidPosition ||
        position.character > endValidPosition
      ) {
        return null
      }

      const workspaceRoot = workspace.workspaceFolders?.[0]?.uri
      if (workspaceRoot == null) {
        void window.showErrorMessage("Couldn't find workspace root")
        return
      }
      const cwd = Uri.joinPath(workspaceRoot, "backend-rs/src")
      const controller = new AbortController()
      this.disposables.push(
        token.onCancellationRequested(() => {
          controller.abort()
        }),
      )
      // add 1 to start and end to include quotes in selection highlight
      const start = line.indexOf(jsPath)
      const end = start + jsPath.length
      const originSelectionRange = new Range(
        new Position(position.line, start - 1),
        new Position(position.line, end + 1),
      )
      return findRustUrlLocation(
        jsPath,
        method,
        cwd.fsPath,
        controller.signal,
      ).then((res) => {
        if (res == null) {
          return null
        }
        const start = res.line.indexOf(`"${jsPath}"`)
        const end = start + jsPath.length + 2
        return [
          {
            originSelectionRange,
            targetUri: res.uri,
            targetRange: new Range(
              new Position(res.lineNumber, 0),
              new Position(res.lineNumber, 0),
            ),
            targetSelectionRange: new Range(
              new Position(res.lineNumber, start),
              new Position(res.lineNumber, end),
            ),
          } satisfies LocationLink,
        ]
      })
    }
    return null
  }
}
