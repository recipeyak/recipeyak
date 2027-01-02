import * as stylex from "@stylexjs/stylex"

const styles = stylex.create({
  title: {
    textAlign: "center",
    fontSize: "10rem",
    fontWeight: 700,
  },
  message: {
    textAlign: "center",
    fontSize: "3rem",
  },
})

export const NotFoundPage = () => (
  // oxlint-disable-next-line react/forbid-elements
  <section>
    <h1 {...stylex.props(styles.title)}>404</h1>

    {/* oxlint-disable-next-line react/forbid-elements */}
    <p {...stylex.props(styles.message)}>Nothing here 🌵</p>
  </section>
)
