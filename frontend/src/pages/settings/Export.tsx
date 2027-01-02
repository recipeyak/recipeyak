import * as stylex from "@stylexjs/stylex"
import { Download } from "lucide-react"

import { pathRecipesExportJson, pathRecipesExportYaml } from "@/paths"
import { shared } from "@/sharedStyles"
import { text } from "@/textStyles"

const styles = stylex.create({
  link: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
    paddingInline: "0.75rem",
    paddingBlock: "0.5rem",
  },
  root: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  label: {
    fontWeight: 700,
  },
  links: {
    display: "flex",
    gap: "0.5rem",
  },
})

function ExportLink({
  href,
  children,
}: {
  href: string
  children: React.ReactNode
}) {
  return (
    <a href={href} {...stylex.props(shared.linkButton, styles.link)}>
      <Download size={20} />
      <span>{children}</span>
    </a>
  )
}

export function Export() {
  return (
    <div {...stylex.props(styles.root)}>
      <label {...stylex.props(text.xl, styles.label)}>Export</label>
      <div {...stylex.props(styles.links)}>
        <ExportLink href={pathRecipesExportYaml({})}>recipes.yaml</ExportLink>
        <ExportLink href={pathRecipesExportJson({})}>recipes.json</ExportLink>
      </div>
    </div>
  )
}
