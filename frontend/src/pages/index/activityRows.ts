import groupBy from "lodash-es/groupBy"
import uniqBy from "lodash-es/uniqBy"

import { toISODateString } from "@/date"
import { useActivityList } from "@/queries/useActivityList"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"

export type ActivityEvent = ResponseFromUse<typeof useActivityList>[number]
export type ActivityUser = NonNullable<ActivityEvent["createdBy"]>
export type ActivityRecipe = ActivityEvent["recipe"]
export type ActivityComment = {
  readonly id: number
  readonly text: string
  readonly attachments: NonNullable<ActivityEvent["note"]>["attachments"]
  readonly createdBy: ActivityUser | null
}

export type ActivityRow =
  | {
      readonly type: "recipe"
      readonly id: string
      readonly created: string
      readonly verb: string
      readonly users: readonly ActivityUser[]
      readonly recipe: ActivityRecipe
      readonly comments: readonly ActivityComment[]
      readonly linkedNoteId: number | null
    }
  | {
      readonly type: "added"
      readonly id: string
      readonly created: string
      readonly verb: string
      readonly users: readonly ActivityUser[]
      readonly recipes: readonly ActivityRecipe[]
    }

function isAdded(event: ActivityEvent) {
  return event.action === "created"
}

function uniqUsers(events: readonly ActivityEvent[]): ActivityUser[] {
  return uniqBy(
    events.flatMap((e) => (e.createdBy != null ? [e.createdBy] : [])),
    (u) => u.id,
  )
}

function getComments(events: readonly ActivityEvent[]): ActivityComment[] {
  return events
    .flatMap((e) =>
      e.note != null ? [{ ...e.note, createdBy: e.createdBy }] : [],
    )
    .reverse()
}

function getCommentVerb(comments: readonly ActivityComment[]) {
  if (comments.some((c) => c.text.trim() !== "")) {
    return "commented"
  }
  const photoCount = comments.reduce((n, c) => n + c.attachments.length, 0)
  if (photoCount === 0) {
    return "commented"
  }
  return photoCount === 1 ? "added a photo" : "added photos"
}

const COUNT_WORDS = [
  "zero",
  "one",
  "two",
  "three",
  "four",
  "five",
  "six",
  "seven",
  "eight",
  "nine",
]

function formatCount(count: number): string {
  return COUNT_WORDS[count] ?? count.toString()
}

function getVerb(
  headline: ActivityEvent | undefined,
  comments: readonly ActivityComment[],
) {
  if (headline == null) {
    return getCommentVerb(comments)
  }
  return isAdded(headline) ? "added a recipe" : "archived a recipe"
}

function hidePrimaryImage(
  comments: readonly ActivityComment[],
  recipe: ActivityRecipe,
): ActivityComment[] {
  return comments.flatMap((comment) => {
    const attachments = comment.attachments.filter(
      (x) => x.id !== recipe.primaryImage?.id,
    )
    const isDuplicate =
      attachments.length === 0 &&
      comment.attachments.length > 0 &&
      comment.text.trim() === ""
    return isDuplicate ? [] : [{ ...comment, attachments }]
  })
}

function toRecipeRow(events: readonly ActivityEvent[]): ActivityRow {
  const latest = events[0]
  const comments = getComments(events)
  const headline =
    events.find((e) => e.action === "archived") ?? events.find(isAdded)
  return {
    type: "recipe",
    id: latest.id,
    created: latest.created,
    verb: getVerb(headline, comments),
    users: uniqUsers(headline != null ? [headline] : events),
    recipe: latest.recipe,
    comments: hidePrimaryImage(comments, latest.recipe),
    linkedNoteId: headline == null ? (comments.at(-1)?.id ?? null) : null,
  }
}

function toAddedRow(events: readonly ActivityEvent[]): ActivityRow {
  if (events.length === 1) {
    return toRecipeRow(events)
  }
  const latest = events[0]
  return {
    type: "added",
    id: latest.id,
    created: latest.created,
    users: uniqUsers(events),
    verb: `added ${formatCount(events.length)} recipes`,
    recipes: events.map((e) => e.recipe),
  }
}

function isOnlyAdded(events: readonly ActivityEvent[]) {
  return (
    events.some(isAdded) &&
    events.every((e) => isAdded(e) || e.note != null) &&
    hidePrimaryImage(getComments(events), events[0].recipe).length === 0
  )
}

export function buildActivityRows(
  events: readonly ActivityEvent[],
): ActivityRow[] {
  const byRecipe = Object.values(
    groupBy(
      events,
      (e) => `${e.recipe.id}:${toISODateString(new Date(e.created))}`,
    ),
  )
  const added = byRecipe.filter(isOnlyAdded).flat().filter(isAdded)
  const addedByUser = Object.values(
    groupBy(
      added,
      (e) =>
        `${e.createdBy?.id ?? "unknown"}:${toISODateString(new Date(e.created))}`,
    ),
  )
  return [
    ...byRecipe.filter((group) => !isOnlyAdded(group)).map(toRecipeRow),
    ...addedByUser.map(toAddedRow),
  ].sort((a, b) => Date.parse(b.created) - Date.parse(a.created))
}

export type ActivityDay = {
  readonly date: string
  readonly rows: readonly ActivityRow[]
}

export function groupRowsByDay(rows: readonly ActivityRow[]): ActivityDay[] {
  return Object.entries(
    groupBy(rows, (row) => toISODateString(new Date(row.created))),
  ).map(([date, rows]) => ({ date, rows }))
}
