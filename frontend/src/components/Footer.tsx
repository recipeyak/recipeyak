import * as stylex from "@stylexjs/stylex"

import { GIT_SHA } from "@/settings"
import { breakpoints } from "@/tokens.stylex"
import { useSentryFeedback } from "@/useSentryFeedback"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  root: {
    marginTop: "auto",
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    paddingInline: "1rem",
    paddingBlock: "1.5rem",
    fontSize: "14px",
  },
  text: {
    fontWeight: 600,
    display: { default: null, [breakpoints.print]: "none" },
  },
  link: {
    fontWeight: 500,
  },
  container: {
    cursor: "pointer",
  },
})

export const Footer = (props: { xstyle?: XStyle }) => {
  const feedback = useSentryFeedback()
  return (
    <footer {...stylex.props(styles.root, props.xstyle)}>
      <span {...stylex.props(styles.text)}>
        Recipe Yak •{" "}
        <a
          href={`https://github.com/recipeyak/recipeyak/commit/${GIT_SHA}`}
          {...stylex.props(styles.link)}
        >
          {GIT_SHA.slice(0, 7)}
        </a>{" "}
      </span>
      {feedback && (
        <span {...stylex.props(styles.text)}>
          <div
            {...stylex.props(styles.container)}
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
