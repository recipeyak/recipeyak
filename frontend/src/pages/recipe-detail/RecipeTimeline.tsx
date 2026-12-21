import format from "date-fns/format"
import parseISO from "date-fns/parseISO"
import { Link } from "react-router-dom"

import { formatHumanDate } from "@/date"
import { SectionTitle } from "@/pages/recipe-detail/RecipeHelpers"
import { pathSchedule } from "@/paths"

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
  return (
    <li className="mb-2 rounded-md border border-solid border-[--color-border] bg-[--color-background-calendar-day] p-2 font-medium">
      {children}
    </li>
  )
}

function TimelineList({ children }: { children: React.ReactNode }) {
  return (
    <ol className="ml-2 list-none border-[0px] border-l-[2px] border-solid py-2 pl-2">
      {children}
    </ol>
  )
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
    <div className="max-w-[600px]">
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
