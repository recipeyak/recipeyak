import * as stylex from "@stylexjs/stylex"
import {
  addDays,
  eachDayOfInterval,
  format,
  parseISO,
  startOfDay,
  startOfWeek,
} from "date-fns"
import { sortBy } from "lodash-es"
import { Link } from "react-router-dom"

import { Loader } from "@/components/Loader"
import { NavPage } from "@/components/Page"
import { TeamChannelProvider } from "@/components/TeamChannelProvider"
import { Activity } from "@/pages/index/Activity"
import { SectionContainer, SectionTitle } from "@/pages/index/HomeSection"
import { Recipe, RecipeSlide } from "@/pages/index/RecipeSlide"
import { pathSchedule } from "@/paths"
import { useRecentlyViewedRecipesList } from "@/queries/useRecentlyViewedRecipesList"
import { useScheduledRecipeList } from "@/queries/useScheduledRecipeList"
import { colors, fontSizes } from "@/tokens.stylex"
import { useCurrentDay } from "@/useCurrentDay"
import { useUser } from "@/useUser"

const styles = stylex.create({
  root: {
    display: "flex",
  },
  dayLabel: {
    marginRight: "0.5rem",
    minWidth: "2.5rem",
    textAlign: "right",
    fontSize: fontSizes.sm,
    fontWeight: 700,
  },
  dayRecipes: {
    display: "flex",
    flexGrow: 1,
    flexDirection: "column",
    gap: "0.25rem",
  },
  noRecipes: {
    color: colors.textMuted,
  },
  sectionItems: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  sections: {
    marginTop: "0.5rem",
    display: "flex",
    flexWrap: "wrap",
    alignItems: "flex-start",
    justifyContent: "center",
    gap: "1rem",
  },
})

function ScheduledRecipe(props: {
  readonly day: string
  readonly recipes: Recipe[]
}) {
  return (
    <div {...stylex.props(styles.root)}>
      <div {...stylex.props(styles.dayLabel)}>{props.day}</div>
      <div {...stylex.props(styles.dayRecipes)}>
        {props.recipes.length === 0 ? (
          <div {...stylex.props(styles.noRecipes)}>—</div>
        ) : null}
        {props.recipes.map((x) => (
          <RecipeSlide key={x.id} recipe={x} />
        ))}
      </div>
    </div>
  )
}

type RecipeSchedule = { readonly day: string; readonly recipes: Recipe[] }

function buildSchedule(
  schedule: readonly {
    readonly on: string
    readonly recipe: Recipe
  }[],
  start: Date,
  end: Date,
): readonly RecipeSchedule[] {
  const newSchedule: {
    [key: string]: Recipe[] | undefined
  } = {}
  eachDayOfInterval({
    start,
    end,
  }).forEach((day) => {
    newSchedule[day.toISOString()] = []
  })
  schedule.forEach((x) => {
    const date = parseISO(x.on)
    const s = newSchedule[date.toISOString()]
    if (s == null) {
      return
    }
    newSchedule[date.toISOString()]?.push({
      id: x.recipe.id,
      name: x.recipe.name,
      author: x.recipe.author,
      archivedAt: x.recipe.archivedAt,
      primaryImage: x.recipe.primaryImage,
    })
  })
  return Object.entries(newSchedule).map(([key, value]): RecipeSchedule => {
    return { day: format(parseISO(key), "E"), recipes: value || [] }
  })
}

function useSchedulePreview() {
  const start = startOfDay(useCurrentDay())
  const end = addDays(start, 6)
  const startOfWeekMs = startOfWeek(start).getTime()
  const res = useScheduledRecipeList({
    startOfWeekMs,
  })

  if (res.data == null) {
    return null
  }
  return buildSchedule(
    sortBy(res.data.scheduledRecipes, (x) => new Date(x.created)).map(
      (scheduledRecipe) => ({
        on: scheduledRecipe.on,
        recipe: {
          id: scheduledRecipe.recipe.id.toString(),
          name: scheduledRecipe.recipe.name,
          author: scheduledRecipe.recipe.author,
          archivedAt: scheduledRecipe.recipe.archivedAt,
          primaryImage: scheduledRecipe.recipe.primaryImage,
        },
      }),
    ),
    start,
    end,
  )
}

function SchedulePreview() {
  const scheduledRecipes = useSchedulePreview()
  return (
    <SectionContainer>
      <Link to={pathSchedule({})}>
        <SectionTitle>Schedule</SectionTitle>
      </Link>
      <div {...stylex.props(styles.sectionItems)}>
        {scheduledRecipes?.map((x) => (
          <ScheduledRecipe key={x.day} day={x.day} recipes={x.recipes} />
        ))}
      </div>
    </SectionContainer>
  )
}

function RecentlyViewed() {
  const recipes = useRecentlyViewedRecipesList()

  return (
    <SectionContainer>
      <SectionTitle>Recently Viewed</SectionTitle>
      <div {...stylex.props(styles.sectionItems)}>
        {recipes.isError ? (
          <div>error loading</div>
        ) : recipes.data == null ? (
          <Loader align="left" />
        ) : recipes.data.length === 0 ? (
          <div>no recipes viewed</div>
        ) : (
          recipes.data.map((r) => <RecipeSlide key={r.id} recipe={r} />)
        )}
      </div>
    </SectionContainer>
  )
}

export const UserHome = () => {
  const user = useUser()
  return (
    <TeamChannelProvider kind="calendar" id={user.calendarID}>
      <NavPage title="Home">
        <div {...stylex.props(styles.sections)}>
          <SchedulePreview />

          <RecentlyViewed />
          <Activity />
        </div>
      </NavPage>
    </TeamChannelProvider>
  )
}
