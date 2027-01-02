import * as stylex from "@stylexjs/stylex"

import { NavPage } from "@/components/Page"
import { TeamChannelProvider } from "@/components/TeamChannelProvider"
import { Calendar } from "@/pages/schedule/Calendar"
import { breakpoints } from "@/tokens.stylex"
import { useUser } from "@/useUser"

const styles = stylex.create({
  page: {
    order: 2,
    display: "flex",
    height: "calc(100vh - 3rem)",
    flexGrow: 1,
    paddingInline: "0.5rem",
    paddingTop: { default: "0.5rem", [breakpoints.sm]: 0 },
  },
})

export function SchedulePage() {
  const user = useUser()
  return (
    <TeamChannelProvider kind="calendar" id={user.calendarID}>
      <NavPage noContainer title="Schedule">
        <div {...stylex.props(styles.page)}>
          <Calendar />
        </div>
      </NavPage>
    </TeamChannelProvider>
  )
}
