import * as stylex from "@stylexjs/stylex"

const styles = stylex.create({
  root: {
    borderRadius: "1.5rem",
    borderWidth: "1px",
    borderStyle: "solid",
    paddingInline: "0.5rem",
    paddingBlock: 0,
    textAlign: "center",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    fontWeight: 500,
  },
  success: {
    borderColor: "#16a34a",
    color: "#22c55e",
  },
  error: {
    borderColor: "#dc2626",
    color: "#ef4444",
  },
})

export function Badge({
  status,
  children,
}: {
  status: "success" | "error"
  children: React.ReactNode
}) {
  return (
    <div
      {...stylex.props(
        styles.root,
        status === "success" && styles.success,
        status === "error" && styles.error,
      )}
    >
      {children}
    </div>
  )
}
