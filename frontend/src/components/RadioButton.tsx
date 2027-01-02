import * as stylex from "@stylexjs/stylex"
import * as React from "react"

interface ITypelessInput extends Omit<
  React.InputHTMLAttributes<HTMLInputElement>,
  "type" | "className"
> {
  xstyle?: stylex.StyleXStyles
}

export function RadioButton({ xstyle, ...props }: ITypelessInput) {
  // oxlint-disable-next-line react/forbid-elements
  return <input {...props} {...stylex.props(xstyle)} type="radio" />
}
