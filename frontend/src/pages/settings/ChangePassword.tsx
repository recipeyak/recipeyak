import * as stylex from "@stylexjs/stylex"
import { Link } from "react-router-dom"

import { BetterLabel } from "@/components/Label"
import { pathPassword } from "@/paths"
import { shared } from "@/sharedStyles"
import { text } from "@/textStyles"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  link: {
    alignSelf: "flex-start",
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
  },
})

export function ChangePassword() {
  return (
    <div {...stylex.props(styles.root)}>
      <BetterLabel>Password</BetterLabel>
      <Link
        to={pathPassword({})}
        {...stylex.props(text.xs, shared.linkButton, styles.link)}
      >
        Change password
      </Link>
    </div>
  )
}
