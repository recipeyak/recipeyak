import * as stylex from "@stylexjs/stylex"

import { colors } from "@/tokens.stylex"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  input: {
    position: "relative",
    zIndex: 1,
    width: "100%",
    appearance: "none",
    alignItems: "center",
    justifyContent: "flex-start",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.5rem",
    paddingBlock: "5px",
    verticalAlign: "top",
    fontSize: "1rem",
    lineHeight: "1.5rem",
    color: colors.text,
    boxShadow: "inset 0 1px 2px rgba(10,10,10,0.1)",
    transitionProperty: "border-color,box-shadow",
    transitionTimingFunction: "cubic-bezier(0.4, 0, 0.2, 1)",
    transitionDuration: "200ms",
    "::placeholder": { color: colors.inputPlaceholder },
  },
  error: {
    borderColor: colors.danger,
  },
})

export const inputStyles = (props: {
  error?: boolean
  xstyle?: XStyle
}): XStyle => [styles.input, props.error && styles.error, props.xstyle]
