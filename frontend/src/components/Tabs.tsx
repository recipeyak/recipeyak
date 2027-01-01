import * as stylex from "@stylexjs/stylex"
import React from "react"

const styles = stylex.create({
  root: {
    display: "flex",
    gap: "0.75rem",
  },
  tabRoot: {
    display: "flex",
    paddingBottom: "0.25rem",
    fontSize: "1.125rem",
    lineHeight: "1.75rem",
    fontWeight: 500,
    textUnderlineOffset: "4px",
  },
  active: {
    textDecorationLine: "underline",
  },
})

interface ITabsProps {
  readonly children: React.ReactElement<ITabProps>[]
}

export function Tabs({ children }: ITabsProps) {
  return <div {...stylex.props(styles.root)}>{children}</div>
}

interface ITabProps {
  readonly isActive?: boolean
  readonly children: React.ReactNode
  readonly onClick?: () => void
}

export function Tab({ isActive, children, onClick }: ITabProps) {
  return (
    <div
      {...stylex.props(styles.tabRoot, isActive && styles.active)}
      onClick={onClick}
    >
      {children}
    </div>
  )
}
