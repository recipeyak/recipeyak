import * as stylex from "@stylexjs/stylex"

import { formatAbsoluteDateTime, formatHumanDateTime } from "@/date"
import { breakpoints, colors, fontSizes } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    fontSize: fontSizes.sm,
    color: { default: colors.textMuted, [breakpoints.print]: "black" },
  },
})

export function NoteTimeStamp({ created }: { readonly created: string }) {
  const date = new Date(created)
  const prettyDate = formatAbsoluteDateTime(date, { includeYear: true })
  const humanizedDate = formatHumanDateTime(date)
  return (
    <time title={prettyDate} dateTime={created} {...stylex.props(styles.root)}>
      {humanizedDate}
    </time>
  )
}
