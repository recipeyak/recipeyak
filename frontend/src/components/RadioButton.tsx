import * as React from "react"

interface ITypelessInput extends Omit<
  React.InputHTMLAttributes<HTMLInputElement>,
  "type"
> {}

export function RadioButton(props: ITypelessInput) {
  // oxlint-disable-next-line react/forbid-elements
  return <input {...props} type="radio" />
}
