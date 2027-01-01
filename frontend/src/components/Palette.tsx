import * as stylex from "@stylexjs/stylex"
import { forwardRef } from "react"

import { SearchInput } from "@/components/SearchInput"
import { breakpoints, colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    pointerEvents: "none",
    position: "fixed",
    insetInline: 0,
    top: "2px",
    zIndex: 1000,
    display: "flex",
    width: "100%",
    justifyContent: "center",
  },
  column: {
    pointerEvents: "auto",
    display: "flex",
    width: "100%",
    flexDirection: "column",
    gap: "0.5rem",
    borderRadius: "0.75rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.5rem",
    paddingBottom: "0.25rem",
    paddingTop: "0.75rem",
    insetInline: { default: null, [breakpoints.sm]: "unset" },
    maxWidth: { default: null, [breakpoints.sm]: "600px" },
  },
  row: {
    zIndex: 1,
    display: "flex",
    width: "100%",
    alignItems: "center",
    justifyContent: "flex-start",
    gap: "0.25rem",
    borderRadius: "0.375rem",
    backgroundColor: colors.backgroundCard,
    paddingLeft: "0.25rem",
  },
  searchInput: {
    width: "100%",
    borderStyle: "none",
    backgroundColor: "transparent",
    paddingBlock: "5px",
    paddingRight: "0.5rem",
    fontSize: "1rem",
    lineHeight: "1.5rem",
    color: colors.text,
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
    "::placeholder": { color: colors.inputPlaceholder },
  },
  divider: {
    margin: 0,
  },
  suggestionInfo: {
    textAlign: "center",
    color: colors.textMuted,
  },
  suggestion: {
    overflowX: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    padding: "0.5rem",
  },
  container: {
    paddingTop: "0.5rem",
  },
  paletteColumn: {
    marginBottom: "0.25rem",
    display: "flex",
    width: "100%",
    flexDirection: "column",
    gap: "0.25rem",
  },
})

export const Palette = forwardRef(
  (
    {
      suggestions,
      footer,
      value,
      icon,
      onChange,
      onKeyDown,
    }: {
      icon: React.ReactNode
      suggestions: React.ReactNode[]
      footer?: React.ReactNode
      value: string
      onChange: (e: React.ChangeEvent<HTMLInputElement>) => void
      onKeyDown: (e: React.KeyboardEvent<HTMLInputElement>) => void
    },
    ref: React.ForwardedRef<HTMLDivElement>,
  ) => {
    return (
      <div {...stylex.props(styles.root)} ref={ref}>
        <div {...stylex.props(styles.column)}>
          <div
            {...stylex.props(styles.row)}
            onClick={(e) => {
              // Allow clicking on the input -- it shouldn't close the modal
              e.stopPropagation()
            }}
          >
            {icon}
            <SearchInput
              value={value}
              autoFocus
              xstyle={styles.searchInput}
              placeholder=""
              onChange={(e) => {
                onChange(e)
              }}
              onKeyDown={onKeyDown}
            />
          </div>
          <hr {...stylex.props(styles.divider)} />
          {suggestions.length === 0 && (
            <div
              {...stylex.props(
                styles.suggestionInfo,
                styles.suggestion,
                styles.container,
              )}
            >
              No Results Found
            </div>
          )}
          <div {...stylex.props(styles.paletteColumn)}>{suggestions}</div>
          {footer}
        </div>
      </div>
    )
  },
)
