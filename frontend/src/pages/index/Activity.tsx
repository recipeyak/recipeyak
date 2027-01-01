import * as stylex from "@stylexjs/stylex"
import { parseISO } from "date-fns"
import { ChevronDown, ChevronRight } from "lucide-react"
import React, { useState } from "react"
import { Link } from "react-router-dom"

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
import { colors, fontSizes, lineHeights, palette } from "@/tokens.stylex"
import { recipeURL } from "@/urls"

const styles = stylex.create({
  overlappingAvatar: {
    marginLeft: "-0.375rem",
  },
  medium: {
    fontWeight: 500,
  },
  aboveRowTarget: {
    position: "relative",
    zIndex: 3,
  },
  byline: {
    display: "flex",
    alignItems: "center",
    gap: "0.375rem",
    paddingBottom: "0.25rem",
  },
  quiet: {
    fontSize: "0.85rem",
    color: colors.textMuted,
  },
  avatars: {
    display: "flex",
    flexShrink: 0,
  },
  photoRow: {
    isolation: "isolate",
    display: "flex",
    gap: "0.25rem",
  },
  photo: {
    position: "relative",
    width: "1.75rem",
  },
  hiddenPhotoCount: {
    position: "absolute",
    inset: 0,
    zIndex: 20,
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    borderRadius: "0.375rem",
    backgroundColor: palette.imageOverlay,
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    fontWeight: 500,
    color: "white",
  },
  comment: {
    display: "flex",
    flexDirection: "column",
    gap: "0.375rem",
  },
  commentLink: {
    position: "absolute",
    inset: 0,
    zIndex: 1,
  },
  commentText: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 2,
  },
  firstComment: {
    marginTop: "-0.125rem",
  },
  textAbovePhotos: {
    marginBottom: "-0.125rem",
  },
  entry: {
    position: "relative",
    isolation: "isolate",
    display: "flex",
    flexDirection: "column",
    gap: "0.125rem",
    wordBreak: "break-word",
  },
  recipe: {
    paddingBottom: "0.25rem",
  },
  rowTarget: {
    "::after": {
      content: "''",
      position: "absolute",
      inset: "-0.5rem",
      zIndex: 2,
    },
  },
  addedRecipe: {
    paddingBottom: "0.375rem",
  },
  showMore: {
    position: "static",
    cursor: "pointer",
    borderStyle: "none",
    backgroundColor: "inherit",
    paddingInline: 0,
    paddingBlock: "0.25rem",
    textAlign: "left",
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    fontWeight: 500,
    color: colors.textMuted,
  },
  days: {
    display: "flex",
    flexDirection: "column",
    gap: "1rem",
    paddingTop: "0.25rem",
  },
  day: {
    display: "flex",
    flexDirection: "column",
    gap: "0.75rem",
  },
  title: {
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    fontWeight: 500,
  },
  dayRows: {
    display: "flex",
    flexDirection: "column",
    alignItems: "stretch",
    gap: "1rem",
  },
})

const MAX_ROWS = 8
const MAX_COMMENTS = 2
const MAX_RECIPES = 3
const MAX_PHOTOS = 4

function noteURL(recipe: ActivityRecipe, noteId: number) {
  return `${recipeURL(recipe.id, recipe.name)}#note-${noteId}`
}

function UserLink({ user }: { user: ActivityUser }) {
  return (
    <Link
      {...stylex.props(styles.medium, styles.aboveRowTarget)}
      to={pathProfileById({ userId: user.id.toString() })}
    >
      {user.name}
    </Link>
  )
}

function UserNames({ users }: { users: readonly ActivityUser[] }) {
  if (users.length === 0) {
    return <span {...stylex.props(styles.medium)}>Someone</span>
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
    <div {...stylex.props(styles.byline, styles.quiet)}>
      <div {...stylex.props(styles.avatars)} aria-hidden>
        {users.length === 0 ? (
          <Avatar avatarURL={null} size={20} />
        ) : (
          users.map((user, i) => (
            <Avatar
              key={user.id}
              avatarURL={user.avatar_url}
              size={20}
              xstyle={i > 0 && styles.overlappingAvatar}
            />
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
    <div {...stylex.props(styles.photoRow)}>
      {attachments.slice(0, MAX_PHOTOS).map((x, i) => (
        <div key={x.id} {...stylex.props(styles.photo)}>
          <FilePreview
            src={x.url}
            backgroundUrl={x.backgroundUrl}
            contentType={x.contentType}
            fill
          />
          {hiddenPhotos > 0 && i === MAX_PHOTOS - 1 && (
            <div {...stylex.props(styles.hiddenPhotoCount)}>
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
    <div {...stylex.props(styles.comment, styles.aboveRowTarget)}>
      <Link
        to={noteURL(recipe, comment.id)}
        aria-label={`View comment on ${recipe.name}`}
        {...stylex.props(styles.commentLink)}
      />
      {(hasText || showName) && (
        <div
          {...stylex.props(
            styles.commentText,
            isFirst && styles.firstComment,
            hasPhotos && styles.textAbovePhotos,
          )}
        >
          {showName && comment.createdBy != null && (
            <>
              <span {...stylex.props(styles.medium)}>
                {comment.createdBy.name}
              </span>{" "}
            </>
          )}
          {hasText && (
            <Markdown inline raisedLinks>
              {comment.text}
            </Markdown>
          )}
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
    <div {...stylex.props(styles.entry)}>
      <Byline users={users} verb={row.verb} />
      <RecipeSlide
        recipe={recipe}
        to={url}
        imageSize={40}
        xstyle={[styles.recipe, styles.rowTarget]}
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
        <div {...stylex.props(styles.quiet)}>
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
    <div {...stylex.props(styles.entry)}>
      <Byline users={users} verb={row.verb} />
      {visibleRecipes.map((recipe) => (
        <RecipeSlide
          key={recipe.id}
          recipe={recipe}
          imageSize={40}
          xstyle={[styles.addedRecipe, styles.aboveRowTarget]}
        />
      ))}
      {isCollapsible && (
        <Button
          variant="nostyle"
          aria-expanded={isExpanded}
          xstyle={[styles.showMore, !isExpanded && styles.rowTarget]}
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
    <div {...stylex.props(styles.days)}>
      {groupRowsByDay(rows.slice(0, MAX_ROWS)).map((day) => (
        <div key={day.date} {...stylex.props(styles.day)}>
          <h2 {...stylex.props(styles.title)}>
            <time dateTime={day.date}>
              {formatHumanDay(parseISO(day.date))}
            </time>
          </h2>
          <div {...stylex.props(styles.dayRows)}>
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
