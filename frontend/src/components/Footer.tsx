import * as stylex from "@stylexjs/stylex"

import { GIT_SHA } from "@/settings"
import { breakpoints, fontSizes } from "@/tokens.stylex"
import { useSentryFeedback } from "@/useSentryFeedback"

const styles = stylex.create({
  root: {
    marginTop: "auto",
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    paddingInline: "1rem",
    paddingBlock: "1.5rem",
    fontSize: fontSizes.sm,
  },
  section: {
    fontWeight: 600,
    display: { default: null, [breakpoints.print]: "none" },
  },
  link: {
    fontWeight: 500,
  },
  feedback: {
    cursor: "pointer",
  },
})

export const Footer = (props: { xstyle?: stylex.StyleXStyles }) => {
  const feedback = useSentryFeedback()
  return (
    <footer {...stylex.props(styles.root, props.xstyle)}>
      <span {...stylex.props(styles.section)}>
        Recipe Yak •{" "}
        <a
          href={`https://github.com/recipeyak/recipeyak/commit/${GIT_SHA}`}
          {...stylex.props(styles.link)}
        >
          {GIT_SHA.slice(0, 7)}
        </a>{" "}
      </span>
      {feedback && (
        <span {...stylex.props(styles.section)}>
          <div
            {...stylex.props(styles.feedback)}
            onClick={() => {
              void feedback.open()
            }}
          >
            Send Feedback
          </div>
        </span>
      )}
    </footer>
  )
}
