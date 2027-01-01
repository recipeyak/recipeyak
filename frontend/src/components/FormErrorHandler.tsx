import * as stylex from "@stylexjs/stylex"

import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    marginTop: "0.25rem",
    display: "block",
    fontSize: fontSizes.xs,
    lineHeight: lineHeights.xs,
    color: colors.danger,
  },
})

interface IFormErrorHandlerProps {
  readonly error: string[] | null | undefined
}

export const FormErrorHandler = ({ error }: IFormErrorHandlerProps) => {
  if (!error) {
    return null
  }
  return (
    <div {...stylex.props(styles.root)}>
      <ul>
        {error.map((e) => (
          <li key={String(e)}>{String(e)}</li>
        ))}
      </ul>
    </div>
  )
}
