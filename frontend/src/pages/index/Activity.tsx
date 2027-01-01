import { parseISO } from "date-fns"
import { ChevronDown, ChevronRight } from "lucide-react"
import React, { useState } from "react"
import { Link } from "react-router-dom"

import { clx } from "@/classnames"
import { Avatar } from "@/components/Avatar"
import { Button } from "@/components/Buttons"
import { Loader } from "@/components/Loader"
import { Markdown } from "@/components/Markdown"
import { formatHumanDay } from "@/date"
import {
  ActivityComment,
  ActivityRecipe,
  ActivityRow,
  ActivityUser,
  buildActivityRows,
  groupRowsByDay,
} from "@/pages/index/activityRows"
import { SectionContainer, SectionTitle } from "@/pages/index/HomeSection"
import { RecipeSlide } from "@/pages/index/RecipeSlide"
import { FilePreview } from "@/pages/recipe-detail/FilePreview"
import { pathProfileById } from "@/paths"
import { useActivityList } from "@/queries/useActivityList"
import { recipeURL } from "@/urls"

const MAX_ROWS = 8
const MAX_COMMENTS = 2
const MAX_RECIPES = 3
const MAX_PHOTOS = 4

const ROW_CSS = "relative isolate flex flex-col gap-0.5 [word-break:break-word]"
const ROW_TARGET_CSS =
  "after:absolute after:-inset-2 after:z-[2] after:content-['']"
const ABOVE_ROW_TARGET_CSS = "relative z-[3]"
const QUIET_CSS = "text-[0.85rem] text-[--color-text-muted] [&_a]:text-inherit"

function noteURL(recipe: ActivityRecipe, noteId: number) {
  return `${recipeURL(recipe.id, recipe.name)}#note-${noteId}`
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

function Byline({
  users,
  verb,
}: {
  users: readonly ActivityUser[]
  verb: string
}) {
  return (
    <div className={clx("flex items-center gap-1.5 pb-1", QUIET_CSS)}>
      <div className="flex shrink-0 -space-x-1.5" aria-hidden>
        {users.length === 0 ? (
          <Avatar avatarURL={null} size={20} />
        ) : (
          users.map((user) => (
            <Avatar key={user.id} avatarURL={user.avatar_url} size={20} />
          ))
        )}
      </div>
      <div>
        <UserNames users={users} /> {verb}
      </div>
    </div>
  )
}

function CommentPhotos({
  attachments,
}: {
  attachments: ActivityComment["attachments"]
}) {
  const hiddenPhotos = attachments.length - MAX_PHOTOS
  return (
    <div className="isolate flex gap-1">
      {attachments.slice(0, MAX_PHOTOS).map((x, i) => (
        <div key={x.id} className="relative w-7">
          <FilePreview
            src={x.url}
            backgroundUrl={x.backgroundUrl}
            contentType={x.contentType}
            fill
          />
          {hiddenPhotos > 0 && i === MAX_PHOTOS - 1 && (
            <div className="absolute inset-0 z-20 flex items-center justify-center rounded-md bg-black/50 text-sm font-medium text-white">
              +{hiddenPhotos}
            </div>
          )}
        </div>
      ))}
    </div>
  )
}

function Comment({
  comment,
  recipe,
  showName,
  isFirst,
}: {
  comment: ActivityComment
  recipe: ActivityRecipe
  showName: boolean
  isFirst: boolean
}) {
  const hasText = comment.text.trim() !== ""
  const hasPhotos = comment.attachments.length > 0
  return (
    <div className={clx("flex flex-col gap-1.5", ABOVE_ROW_TARGET_CSS)}>
      <Link
        to={noteURL(recipe, comment.id)}
        aria-label={`View comment on ${recipe.name}`}
        className="absolute inset-0 z-[1]"
      />
      {(hasText || showName) && (
        <div
          className={clx(
            "line-clamp-2 [&_a]:relative [&_a]:z-[2]",
            isFirst && "-mt-0.5",
            hasPhotos && "-mb-0.5",
          )}
        >
          {showName && comment.createdBy != null && (
            <>
              <span className="font-medium">{comment.createdBy.name}</span>{" "}
            </>
          )}
          {hasText && <Markdown inline>{comment.text}</Markdown>}
        </div>
      )}
      {hasPhotos && <CommentPhotos attachments={comment.attachments} />}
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
      <Byline users={users} verb={row.verb} />
      <RecipeSlide
        recipe={recipe}
        to={url}
        imageSize={40}
        className={clx("pb-1", ROW_TARGET_CSS)}
      />
      {comments.slice(-MAX_COMMENTS).map((comment, i) => (
        <Comment
          key={comment.id}
          comment={comment}
          recipe={recipe}
          showName={showNames}
          isFirst={i === 0}
        />
      ))}
      {hiddenComments > 0 && (
        <div className={QUIET_CSS}>
          {hiddenComments} more {hiddenComments === 1 ? "comment" : "comments"}
        </div>
      )}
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
      <Byline users={users} verb={row.verb} />
      {visibleRecipes.map((recipe) => (
        <RecipeSlide
          key={recipe.id}
          recipe={recipe}
          imageSize={40}
          className={clx("pb-1.5", ABOVE_ROW_TARGET_CSS)}
        />
      ))}
      {isCollapsible && (
        <Button
          variant="nostyle"
          aria-expanded={isExpanded}
          className={clx(
            "!static !cursor-pointer border-none bg-inherit !px-0 !py-1 text-left !text-sm font-medium !text-[--color-text-muted]",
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
    </div>
  )
}

function ActivityDays({ rows }: { rows: readonly ActivityRow[] }) {
  return (
    <div className="flex flex-col gap-4 pt-1">
      {groupRowsByDay(rows.slice(0, MAX_ROWS)).map((day) => (
        <div key={day.date} className="flex flex-col gap-3">
          <h2 className="text-sm font-medium">
            <time dateTime={day.date}>
              {formatHumanDay(parseISO(day.date))}
            </time>
          </h2>
          <div className="flex flex-col items-stretch gap-4">
            {day.rows.map((row) => {
              switch (row.type) {
                case "recipe":
                  return <RecipeRow key={row.id} row={row} />
                case "added":
                  return <AddedRow key={row.id} row={row} />
              }
            })}
          </div>
        </div>
      ))}
    </div>
  )
}

export function Activity() {
  const activity = useActivityList()
  const rows = buildActivityRows(activity.data ?? [])

  return (
    <SectionContainer>
      <SectionTitle>Activity</SectionTitle>
      {activity.isError ? (
        <div>error loading</div>
      ) : activity.data == null ? (
        <Loader align="left" />
      ) : rows.length === 0 ? (
        <div>no recent activity</div>
      ) : (
        <ActivityDays rows={rows} />
      )}
    </SectionContainer>
  )
}
