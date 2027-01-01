import * as stylex from "@stylexjs/stylex"

import { text } from "@/textStyles"
import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    marginTop: "0.25rem",
    display: "block",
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
    <div {...stylex.props(text.xs, styles.root)}>
      <ul>
        {error.map((e) => (
          <li key={String(e)}>{String(e)}</li>
        ))}
      </ul>
    </div>
  )
}
