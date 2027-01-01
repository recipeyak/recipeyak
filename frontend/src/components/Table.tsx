import * as stylex from "@stylexjs/stylex"
import {
  Cell as AriaCell,
  CellProps,
  Column as AriaColumn,
  Row as AriaRow,
  RowProps,
  Table as AriaTable,
  TableBody as AriaTableBody,
  TableHeader as AriaTableHeader,
} from "react-aria-components"

import { colors, palette, shadows } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    paddingInline: "1rem",
    paddingBlock: "0.5rem",
    verticalAlign: "middle",
    outlineStyle: { default: null, ":focus-visible": "solid" },
    outlineWidth: { default: null, ":focus-visible": "2px" },
    outlineOffset: { default: null, ":focus-visible": "-4px" },
    outlineColor: { default: null, ":focus-visible": palette.tableFocusRing },
  },
  cellContent: {
    display: "flex",
    alignItems: "center",
  },
  scrollArea: {
    position: "relative",
    width: "100%",
    overflow: "auto",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCalendarDay,
    boxShadow: shadows.card,
  },
  table: {
    borderCollapse: "separate",
    borderSpacing: 0,
  },
  columnHeader: {
    position: "sticky",
    top: 0,
    cursor: "default",
    whiteSpace: "nowrap",
    borderTopWidth: 0,
    borderRightWidth: 0,
    borderBottomWidth: "1px",
    borderLeftWidth: 0,
    borderStyle: "solid",
    borderColor: colors.border,
    padding: 0,
    textAlign: "left",
    fontWeight: 700,
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: {
      default: "transparent",
      ":focus-visible": palette.tableFocusRing,
    },
    outlineOffset: { default: "2px", ":focus-visible": "-4px" },
    borderTopLeftRadius: { default: null, ":first-child": "0.375rem" },
    borderTopRightRadius: { default: null, ":last-child": "0.375rem" },
  },
  columnHeaderContent: {
    paddingBlock: "0.25rem",
    paddingLeft: "1rem",
  },
  tableRow: {
    cursor: "default",
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: {
      default: "transparent",
      ":focus-visible": palette.tableFocusRing,
    },
    outlineOffset: { default: "2px", ":focus-visible": "-4px" },
  },
})

export function Cell({
  children,
  xstyle,
  ...rest
}: Omit<CellProps, "children" | "className"> & {
  children: React.ReactNode
  xstyle?: stylex.StyleXStyles
}) {
  return (
    <AriaCell {...stylex.props(styles.root)} {...rest}>
      <div {...stylex.props(styles.cellContent, xstyle)}>{children}</div>
    </AriaCell>
  )
}

export function Table({
  label,
  children,
  xstyle,
  ...rest
}: {
  label: string
  children: React.ReactNode
  ["data-testid"]?: string
  xstyle?: stylex.StyleXStyles
}) {
  return (
    <div {...stylex.props(styles.scrollArea, xstyle)} {...rest}>
      <AriaTable aria-label={label} {...stylex.props(styles.table)}>
        {children}
      </AriaTable>
    </div>
  )
}

export const TableHeader = AriaTableHeader
export const TableBody = AriaTableBody

export function Column({
  isRowHeader,
  children,
}: {
  isRowHeader: boolean
  children: React.ReactNode
}) {
  return (
    <AriaColumn
      isRowHeader={isRowHeader}
      {...stylex.props(styles.columnHeader)}
    >
      <div {...stylex.props(styles.columnHeaderContent)}>{children}</div>
    </AriaColumn>
  )
}

export function Row<T extends object>(props: Omit<RowProps<T>, "className">) {
  return <AriaRow<T> {...stylex.props(styles.tableRow)} {...props} />
}
