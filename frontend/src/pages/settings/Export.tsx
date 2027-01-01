import * as stylex from "@stylexjs/stylex"
import { Download } from "lucide-react"

import { pathRecipesExportJson, pathRecipesExportYaml } from "@/paths"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  link: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.75rem",
    paddingBlock: "0.5rem",
    fontWeight: 500,
  },
  root: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  label: {
    fontSize: fontSizes.xl,
    lineHeight: lineHeights.xl,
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
    <a href={href} {...stylex.props(styles.link)}>
      <Download size={20} />
      <span>{children}</span>
    </a>
  )
}

export function Export() {
  return (
    <div {...stylex.props(styles.root)}>
      <label {...stylex.props(styles.label)}>Export</label>
      <div {...stylex.props(styles.links)}>
        <ExportLink href={pathRecipesExportYaml({})}>recipes.yaml</ExportLink>
        <ExportLink href={pathRecipesExportJson({})}>recipes.json</ExportLink>
      </div>
    </div>
  )
}
