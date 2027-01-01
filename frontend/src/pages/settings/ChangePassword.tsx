import * as stylex from "@stylexjs/stylex"
import { Link } from "react-router-dom"

import { BetterLabel } from "@/components/Label"
import { pathPassword } from "@/paths"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  link: {
    alignSelf: "flex-start",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
    fontSize: fontSizes.xs,
    lineHeight: lineHeights.xs,
    fontWeight: 500,
  },
})

export function ChangePassword() {
  return (
    <div {...stylex.props(styles.root)}>
      <BetterLabel>Password</BetterLabel>
      <Link to={pathPassword({})} {...stylex.props(styles.link)}>
        Change password
      </Link>
    </div>
  )
}
