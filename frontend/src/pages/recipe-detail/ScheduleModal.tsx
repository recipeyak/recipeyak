import * as stylex from "@stylexjs/stylex"
import { format, isToday, parseISO, startOfWeek } from "date-fns"
import { orderBy } from "lodash-es"
import React from "react"
import { Link } from "react-router-dom"

import { Button } from "@/components/Buttons"
import { DateInput } from "@/components/DateInput"
import { Image } from "@/components/Image"
import { Modal } from "@/components/Modal"
import { formatDistanceToNow, formatHumanDate, toISODateString } from "@/date"
import { pathSchedule } from "@/paths"
import { RecipeFetchResponse as Recipe } from "@/queries/useRecipeFetch"
import { useScheduleRecipeCreate } from "@/queries/useScheduledRecipeCreate"
import { addQueryParams } from "@/querystring"
import { fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  recipeName: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
  },
  archived: {
    textDecorationLine: "line-through",
  },
  recipeAuthor: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
  },
  content: {
    display: "flex",
    height: "100%",
    flexDirection: "column",
    gap: "0.5rem",
  },
  stack: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  recentSchedules: {
    display: "flex",
    flexDirection: "column",
  },
  heading: {
    fontWeight: 500,
  },
  recentSchedule: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
  },
  link: {
    flexGrow: 1,
  },
})

type RecentSchedule = Recipe["recentSchedules"][number]

function RecipeItem({
  sources,
  name,
  author,
  archived,
}: {
  sources: {
    url: string
    backgroundUrl: string | null
  } | null
  name: string
  author: string | null
  archived: boolean
}) {
  return (
    <div {...stylex.props(styles.root)}>
      <Image
        width={40}
        height={40}
        size="small"
        sources={sources}
        grayscale={archived}
        rounded
      />
      <div>
        <div {...stylex.props(styles.recipeName, archived && styles.archived)}>
          {name}
        </div>
        <div {...stylex.props(styles.recipeAuthor)}>{author}</div>
      </div>
    </div>
  )
}

export function ScheduleModal({
  isOpen,
  recipeName,
  recipeId,
  isArchived,
  scheduleHistory,
  onOpenChange,
  recipeAuthor,
  recipeImageUrl,
}: {
  readonly isOpen: boolean
  readonly recipeId: number
  readonly recipeName: string
  readonly onOpenChange: (_: boolean) => void
  readonly scheduleHistory: readonly RecentSchedule[]
  readonly recipeAuthor: string | null
  readonly isArchived: boolean
  readonly recipeImageUrl: {
    id: string
    url: string
    backgroundUrl: string | null
  } | null
}) {
  const [isoDate, setIsoDate] = React.useState(toISODateString(new Date()))
  const handleDateChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setIsoDate(e.target.value)
  }

  const scheduledRecipeCreate = useScheduleRecipeCreate()
  const handleSave = () => {
    scheduledRecipeCreate.mutate(
      {
        recipeID: recipeId,
        recipeName,
        on: isoDate,
        recipeAuthor,
        recipePrimaryImage: recipeImageUrl,
      },
      {
        onSuccess: () => {
          onOpenChange(false)
        },
      },
    )
  }

  return (
    <Modal
      isOpen={isOpen}
      onOpenChange={onOpenChange}
      title={"Schedule"}
      children={
        <div {...stylex.props(styles.content)}>
          <RecipeItem
            sources={recipeImageUrl}
            name={recipeName}
            archived={isArchived}
            author={recipeAuthor}
          />
          <DateInput
            id="schedule-data"
            value={toISODateString(isoDate)}
            onChange={handleDateChange}
          />
          <div {...stylex.props(styles.stack)}>
            <Button
              size="normal"
              variant="primary"
              onClick={handleSave}
              disabled={scheduledRecipeCreate.isPending}
            >
              {!scheduledRecipeCreate.isPending ? "Schedule" : "Scheduling..."}
            </Button>
          </div>

          {/* we intentionally hide from view when there are no scheduled
          recipes in the history window -- avoids having an empty state
          */}
          {scheduleHistory.length > 0 && (
            <>
              <div {...stylex.props(styles.recentSchedules)}>
                <div {...stylex.props(styles.heading)}>Recent Schedules</div>
                <div {...stylex.props(styles.stack)}>
                  {orderBy(scheduleHistory, (x) => x.on).map((x, i) => {
                    const on = parseISO(x.on)
                    const week = toISODateString(startOfWeek(on))
                    const to = {
                      pathname: pathSchedule({}),
                      search: addQueryParams(location.search, { week }),
                    }
                    return (
                      <div key={i} {...stylex.props(styles.recentSchedule)}>
                        <Link to={to} {...stylex.props(styles.link)}>
                          {format(on, "E")}, {formatHumanDate(on)}
                          {isToday(on)
                            ? // avoid showing "3 hours ago" for today
                              ""
                            : " · " +
                              formatDistanceToNow(on, {
                                allowFuture: true,
                                ignoreHours: true,
                              })}
                        </Link>
                        <Button size="small" to={to}>
                          View
                        </Button>
                      </div>
                    )
                  })}
                </div>
              </div>
            </>
          )}
        </div>
      }
    />
  )
}
