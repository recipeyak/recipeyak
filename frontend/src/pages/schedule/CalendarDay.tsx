import * as stylex from "@stylexjs/stylex"
import { isSameDay, parseISO } from "date-fns"
import endOfDay from "date-fns/endOfDay"
import format from "date-fns/format"
import isFirstDayOfMonth from "date-fns/isFirstDayOfMonth"
import isWithinInterval from "date-fns/isWithinInterval"
import startOfDay from "date-fns/startOfDay"
import { sortBy } from "lodash-es"
import { useRef } from "react"
import { mergeProps, useDrop } from "react-aria"
import { useLocation } from "react-router"

import { assertNever } from "@/assert"
import { isInsideChangeWindow, toISODateString } from "@/date"
import { DragDrop } from "@/dragDrop"
import {
  CalendarItem,
  ICalendarDragItem,
} from "@/pages/schedule/CalendarDayItem"
import {
  ScheduledRecipe,
  useScheduleRecipeCreate,
} from "@/queries/useScheduledRecipeCreate"
import { useScheduledRecipeDelete } from "@/queries/useScheduledRecipeDelete"
import { useScheduledRecipeUpdate } from "@/queries/useScheduledRecipeUpdate"
import { breakpoints, colors, durations, fontSizes } from "@/tokens.stylex"
import { useCurrentDay } from "@/useCurrentDay"

const styles = stylex.create({
  root: {
    display: { default: "block", [breakpoints.md]: "none" },
  },
  todayDot: {
    marginInline: "0.25rem",
  },
  title: {
    display: "flex",
    fontSize: fontSizes.sm,
  },
  day: {
    display: "flex",
    flexShrink: 0,
    flexGrow: 1,
    flexBasis: 0,
    flexDirection: "column",
    borderWidth: "2px",
    borderStyle: "solid",
    borderColor: "transparent",
    backgroundColor: colors.backgroundCalendarDay,
    padding: "0.25rem",
    transitionProperty: "background-color,border",
    transitionTimingFunction: "cubic-bezier(0.4, 0, 0.2, 1)",
    transitionDuration: durations.fast,
    wordBreak: "break-word",
  },
  selectedDay: {
    borderRadius: "0.375rem",
    borderWidth: "2px",
    borderStyle: "solid",
    borderColor: colors.borderSelectedDay,
  },
  today: {
    borderBottomWidth: "2px",
    borderStyle: "solid",
    borderBottomColor: colors.accent,
  },
  list: {
    display: "flex",
    height: "100%",
    flexDirection: "column",
    gap: "0.75rem",
    overflowY: "auto",
    paddingInline: "0.25rem",
  },
})

function DayOfWeek({ date }: { date: Date }) {
  const dayOfWeek = format(date, "E")
  return (
    <div {...stylex.props(styles.root)}>
      <span>{dayOfWeek}</span>
      <span {...stylex.props(styles.todayDot)}>∙</span>
    </div>
  )
}

const Title = ({ date }: { readonly date: Date }) => {
  const dateFmtText = isFirstDayOfMonth(date) ? "MMM d" : "d"
  return (
    <div {...stylex.props(styles.title)}>
      <DayOfWeek date={date} />
      <span>{format(date, dateFmtText)}</span>
    </div>
  )
}

export function CalendarDay({
  date,
  scheduledRecipes,
}: {
  readonly date: Date
  readonly scheduledRecipes: ScheduledRecipe[]
}) {
  const today = useCurrentDay()
  const isToday = isSameDay(date, today)

  const location = useLocation()
  const params = new URLSearchParams(location.search)
  const start = params.get("shoppingStartDay")
  const startParsed = start != null ? parseISO(start) : null
  const end = params.get("shoppingEndDay")
  const endParsed = end != null ? parseISO(end) : null
  const isSelected =
    startParsed != null &&
    endParsed != null &&
    isWithinInterval(date, {
      start: startOfDay(startParsed),
      end: endOfDay(endParsed),
    })

  const scheduledRecipeDelete = useScheduledRecipeDelete()
  const scheduledRecipeUpdate = useScheduledRecipeUpdate()

  const ref = useRef<HTMLDivElement>(null)
  const { dropProps, isDropTarget: isOver } = useDrop({
    ref,
    // oxlint-disable-next-line typescript/no-misused-promises
    async onDrop(e) {
      const dropItem = e.items[0]
      const data =
        dropItem.kind === "text"
          ? await dropItem.getText("recipeyak/scheduled-recipe")
          : ""
      // oxlint-disable-next-line typescript/consistent-type-assertions
      const item = JSON.parse(data) as ICalendarDragItem
      if (item.type === DragDrop.CAL_RECIPE) {
        if (isDroppable) {
          scheduledRecipeUpdate.mutate({
            scheduledRecipeId: item.scheduledId,
            update: {
              on: date,
            },
          })
        }
      } else {
        assertNever(item.type)
      }
    },
  })

  const scheduled = sortBy(scheduledRecipes, (x) => new Date(x.created))

  const isDroppable = isOver && isInsideChangeWindow(date)

  const isSelectedDay = isSelected || isDroppable
  const scheduledRecipeCreate = useScheduleRecipeCreate()

  const dropCreateProps = {
    onDragOver: (e: React.DragEvent<HTMLDivElement>) => {
      if (e.dataTransfer.types.includes("recipeyak/recipe")) {
        e.dataTransfer.dropEffect = "copy"
      }
    },
    onDrop: (e: React.DragEvent<HTMLDivElement>) => {
      const recipe = e.dataTransfer.getData("recipeyak/recipe")
      if (recipe) {
        // Shape matches the search hit set in SearchPalette's onDragStart.
        // oxlint-disable-next-line typescript/no-unsafe-assignment
        const parsedRecipe: {
          id: number
          name: string
          author?: string | null
          archived_at?: string | null
          primary_image?: {
            url: string
            background_url: string | null
          } | null
        } = JSON.parse(recipe)
        scheduledRecipeCreate.mutate({
          recipeID: parsedRecipe.id,
          on: toISODateString(date),
          recipeName: parsedRecipe.name,
          recipeAuthor: parsedRecipe.author,
          recipeArchivedAt: parsedRecipe.archived_at,
          recipePrimaryImage: parsedRecipe.primary_image
            ? {
                url: parsedRecipe.primary_image.url,
                backgroundUrl: parsedRecipe.primary_image.background_url,
              }
            : null,
        })
        return
      }
    },
  }

  return (
    <div
      {...mergeProps(dropProps, dropCreateProps)}
      ref={ref}
      {...stylex.props(
        styles.day,
        isSelectedDay && styles.selectedDay,
        isToday && !isSelectedDay && styles.today,
      )}
    >
      <Title date={date} />
      <ul {...stylex.props(styles.list)}>
        {scheduled.map((x) => (
          <CalendarItem
            key={x.id}
            scheduledId={x.id}
            createdAt={x.created}
            createdBy={x.createdBy}
            date={date}
            recipeName={x.recipe.name}
            recipeAuthor={x.recipe.author}
            archived={x.recipe.archivedAt != null}
            recipeID={x.recipe.id}
            primaryImage={x.recipe.primaryImage}
            remove={() => {
              scheduledRecipeDelete.mutate({
                scheduledRecipeId: x.id,
              })
            }}
          />
        ))}
      </ul>
    </div>
  )
}
