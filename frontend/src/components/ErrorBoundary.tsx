import * as Sentry from "@sentry/react"
import * as stylex from "@stylexjs/stylex"
import * as React from "react"

import { Button } from "@/components/Buttons"

const styles = stylex.create({
  column: {
    display: "flex",
    height: "100%",
    flexDirection: "column",
    alignItems: "center",
    paddingTop: "12rem",
  },
  errorBoundaryColumn: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  message: {
    display: "flex",
    flexDirection: "column",
    justifyContent: "center",
    gap: 0,
    textAlign: "center",
  },
  title: {
    fontSize: "1.5rem",
    lineHeight: "2rem",
    fontWeight: 500,
  },
  link: {
    fontWeight: 700,
    textDecorationLine: "underline",
  },
})

const ErrorReportButton = () => (
  <Button
    size="small"
    variant="primary"
    onClick={() => {
      Sentry.showReportDialog()
    }}
  >
    Submit error report
  </Button>
)

export function ErrorBoundary({ children }: { children?: React.ReactNode }) {
  return (
    <Sentry.ErrorBoundary
      fallback={(args) => (
        <div {...stylex.props(styles.column)}>
          <div {...stylex.props(styles.errorBoundaryColumn)}>
            <div {...stylex.props(styles.message)}>
              <h1 {...stylex.props(styles.title)}>Recipe Yak</h1>
              <div>Something's gone wrong.</div>
              <div>
                Try to navigating{" "}
                <a {...stylex.props(styles.link)} href="/">
                  home
                </a>
              </div>
            </div>
            {args.eventId && <ErrorReportButton />}
          </div>
        </div>
      )}
    >
      {children}
    </Sentry.ErrorBoundary>
  )
}
