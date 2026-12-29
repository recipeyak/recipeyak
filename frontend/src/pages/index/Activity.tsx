import { ChevronDown, ChevronRight } from "lucide-react"
import React, { useMemo, useState } from "react"
import { Link } from "react-router-dom"

import { clx } from "@/classnames"
import { Button } from "@/components/Buttons"
import { Image } from "@/components/Image"
import { Loader } from "@/components/Loader"
import { Markdown } from "@/components/Markdown"
import { formatAbsoluteDateTime, formatHumanDate } from "@/date"
import {
  ActivityComment,
  ActivityRecipe,
  ActivityRow,
  ActivityUser,
  buildActivityRows,
} from "@/pages/index/activityRows"
import { SectionContainer, SectionTitle } from "@/pages/index/HomeSection"
import { FilePreview } from "@/pages/recipe-detail/FilePreview"
import { pathProfileById } from "@/paths"
import { useActivityList } from "@/queries/useActivityList"
import { recipeURL } from "@/urls"

const MAX_ROWS = 8
const MAX_COMMENTS = 2
const MAX_RECIPES = 3

const ROW_CSS = "relative isolate flex flex-col gap-0.5 [word-break:break-word]"
const ROW_TARGET_CSS =
  "after:absolute after:-inset-2 after:z-[2] after:content-['']"
const ABOVE_ROW_TARGET_CSS = "relative z-[3]"
const QUIET_CSS = "text-[0.85rem] text-[--color-text-quiet] [&_a]:text-inherit"

function noteURL(recipe: ActivityRecipe, noteId: number) {
  return `${recipeURL(recipe.id, recipe.name)}#note-${noteId}`
}

function ActivityDate({ created }: { created: string }) {
  const date = new Date(created)
  return (
    <time
      dateTime={created}
      title={formatAbsoluteDateTime(date, { includeYear: true })}
      className={QUIET_CSS}
    >
      {formatHumanDate(date)}
    </time>
  )
}

function UserLink({ user }: { user: ActivityUser }) {
  return (
    <Link
      className={clx("font-medium", ABOVE_ROW_TARGET_CSS)}
      to={pathProfileById({ userId: user.id.toString() })}
    >
      {user.name}
    </Link>
  )
}

function UserNames({ users }: { users: readonly ActivityUser[] }) {
  if (users.length === 0) {
    return <span className="font-medium">Someone</span>
  }
  return (
    <>
      {users.map((user, i) => (
        <React.Fragment key={user.id}>
          {i > 0 && (i === users.length - 1 ? " and " : ", ")}
          <UserLink user={user} />
        </React.Fragment>
      ))}
    </>
  )
}

function RecipeLink({
  recipe,
  to,
  className,
}: {
  recipe: ActivityRecipe
  to: string
  className: string
}) {
  return (
    <Link to={to} className={clx("flex items-center gap-2 py-1", className)}>
      <Image
        width={30}
        height={30}
        size="small"
        grayscale={recipe.archivedAt != null}
        sources={recipe.primaryImage}
        rounded
      />
      <span
        className={clx(
          "font-bold leading-snug",
          recipe.archivedAt != null && "line-through",
        )}
      >
        {recipe.name}
      </span>
    </Link>
  )
}

function Comment({
  comment,
  recipe,
  showName,
}: {
  comment: ActivityComment
  recipe: ActivityRecipe
  showName: boolean
}) {
  const hasText = comment.text.trim() !== ""
  return (
    <div className={clx("flex flex-col gap-1", ABOVE_ROW_TARGET_CSS)}>
      <Link
        to={noteURL(recipe, comment.id)}
        aria-label={`View comment on ${recipe.name}`}
        className="absolute inset-0 z-[1]"
      />
      {(hasText || showName) && (
        <div className="line-clamp-2 [&_a]:relative [&_a]:z-[2]">
          {showName && comment.createdBy != null && (
            <>
              <span className="font-medium">{comment.createdBy.name}</span>{" "}
            </>
          )}
          {hasText && <Markdown inline>{comment.text}</Markdown>}
        </div>
      )}
      {comment.attachments.length > 0 && (
        <div className="flex flex-wrap gap-1">
          {comment.attachments.slice(0, 2).map((x) => (
            <FilePreview
              key={x.id}
              src={x.url}
              backgroundUrl={x.backgroundUrl}
              contentType={x.contentType}
            />
          ))}
        </div>
      )}
    </div>
  )
}

function RecipeRow({ row }: { row: Extract<ActivityRow, { type: "recipe" }> }) {
  const { recipe, comments, users } = row
  const url =
    row.linkedNoteId != null
      ? noteURL(recipe, row.linkedNoteId)
      : recipeURL(recipe.id, recipe.name)
  const showNames =
    users.length > 1 || comments.some((c) => c.createdBy?.id !== users[0]?.id)
  const hiddenComments = comments.length - MAX_COMMENTS
  return (
    <div className={ROW_CSS}>
      <RecipeLink recipe={recipe} to={url} className={ROW_TARGET_CSS} />
      <div className={QUIET_CSS}>
        <UserNames users={users} /> {row.verb}
      </div>
      {comments.slice(-MAX_COMMENTS).map((comment) => (
        <Comment
          key={comment.id}
          comment={comment}
          recipe={recipe}
          showName={showNames}
        />
      ))}
      {hiddenComments > 0 && (
        <div className={QUIET_CSS}>
          {hiddenComments} more {hiddenComments === 1 ? "comment" : "comments"}
        </div>
      )}
      <ActivityDate created={row.created} />
    </div>
  )
}

function AddedRow({ row }: { row: Extract<ActivityRow, { type: "added" }> }) {
  const { recipes, users } = row
  const [isExpanded, setIsExpanded] = useState(false)
  const isCollapsible = recipes.length > MAX_RECIPES + 1
  const visibleRecipes =
    isCollapsible && !isExpanded ? recipes.slice(0, MAX_RECIPES) : recipes
  const Chevron = isExpanded ? ChevronDown : ChevronRight
  return (
    <div className={ROW_CSS}>
      {visibleRecipes.map((recipe) => (
        <RecipeLink
          key={recipe.id}
          recipe={recipe}
          to={recipeURL(recipe.id, recipe.name)}
          className={ABOVE_ROW_TARGET_CSS}
        />
      ))}
      {isCollapsible && (
        <Button
          variant="nostyle"
          aria-expanded={isExpanded}
          className={clx(
            "!static !cursor-pointer border-none bg-inherit !px-0 !py-1 text-left !text-sm font-medium !text-[--color-text-quiet]",
            !isExpanded && ROW_TARGET_CSS,
          )}
          onClick={() => {
            setIsExpanded((x) => !x)
          }}
        >
          {isExpanded
            ? "Show fewer"
            : `Show ${recipes.length - MAX_RECIPES} more`}
          <Chevron size={14} />
        </Button>
      )}
      <div className={QUIET_CSS}>
        <UserNames users={users} /> {row.verb}
      </div>
      <ActivityDate created={row.created} />
    </div>
  )
}

function ActivityRows({ rows }: { rows: readonly ActivityRow[] }) {
  return (
    <div className="flex flex-col items-stretch gap-5">
      {rows.slice(0, MAX_ROWS).map((row) => {
        switch (row.type) {
          case "recipe":
            return <RecipeRow key={row.id} row={row} />
          case "added":
            return <AddedRow key={row.id} row={row} />
        }
      })}
    </div>
  )
}

export function Activity() {
  const activity = useActivityList()
  const rows = useMemo(
    () => buildActivityRows(activity.data ?? []),
    [activity.data],
  )

  return (
    <SectionContainer>
      <SectionTitle>Activity</SectionTitle>
      {activity.isError ? (
        <div>error loading</div>
      ) : activity.data == null ? (
        <Loader align="left" />
      ) : rows.length === 0 ? (
        <div>no activity yet</div>
      ) : (
        <ActivityRows rows={rows} />
      )}
    </SectionContainer>
  )
}
