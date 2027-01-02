import * as stylex from "@stylexjs/stylex"
import format from "date-fns/format"
import parseISO from "date-fns/parseISO"
import { Link } from "react-router-dom"

import { formatHumanDate } from "@/date"
import { SectionTitle } from "@/pages/recipe-detail/RecipeHelpers"
import { pathSchedule } from "@/paths"
import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  item: {
    marginBottom: "0.5rem",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCalendarDay,
    padding: "0.5rem",
    fontWeight: 500,
  },
  list: {
    marginLeft: "0.5rem",
    listStyleType: "none",
    borderTopWidth: 0,
    borderRightWidth: 0,
    borderBottomWidth: 0,
    borderLeftWidth: "2px",
    borderStyle: "solid",
    paddingBlock: "0.5rem",
    paddingLeft: "0.5rem",
  },
  root: {
    maxWidth: "600px",
  },
})

interface ITimeProps {
  readonly dateTime: Date | string
}
function Time({ dateTime }: ITimeProps) {
  // parseISO treats date-only strings as local time, unlike `new Date`
  const date = typeof dateTime === "string" ? parseISO(dateTime) : dateTime
  const dateFormat = format(date, "yyyy-MM-dd")
  const prettyDate = formatHumanDate(date)
  return (
    <time title={prettyDate} dateTime={dateFormat}>
      {prettyDate}
    </time>
  )
}

function TimelineItem({ children }: { children: React.ReactNode }) {
  return <li {...stylex.props(styles.item)}>{children}</li>
}

function TimelineList({ children }: { children: React.ReactNode }) {
  return <ol {...stylex.props(styles.list)}>{children}</ol>
}
interface IRecipeTimelineProps {
  readonly schedules: ReadonlyArray<{
    readonly id: number
    readonly on: string
  }>
  readonly createdAt: string
}

export function RecipeTimeline({ createdAt, schedules }: IRecipeTimelineProps) {
  return (
    <div {...stylex.props(styles.root)}>
      <SectionTitle>Timeline</SectionTitle>
      <TimelineList>
        {schedules.map((schedule) => (
          <TimelineItem key={schedule.id}>
            📅 Scheduled for{" "}
            <Link
              to={{
                pathname: pathSchedule({}),
                search: `week=${schedule.on}`,
              }}
            >
              <Time dateTime={schedule.on} />
            </Link>
          </TimelineItem>
        ))}
        <TimelineItem>
          🎉 Recipe created on <Time dateTime={createdAt} />
        </TimelineItem>
      </TimelineList>
    </div>
  )
}
