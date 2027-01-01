import { CompiledStyles, InlineStyles, StyleXArray } from "@stylexjs/stylex"

export type XStyle = StyleXArray<
  | CompiledStyles
  | boolean
  | null
  | undefined
  | Readonly<[CompiledStyles, InlineStyles]>
>
