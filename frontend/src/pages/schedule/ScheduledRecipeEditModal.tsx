import * as stylex from "@stylexjs/stylex"
import {
  addDays,
  addWeeks,
  format,
  isSameDay,
  isSameYear,
  max,
  parseISO,
} from "date-fns"
import { CalendarDays, Trash2 } from "lucide-react"
import React from "react"
import { Link } from "react-router-dom"

import { Avatar } from "@/components/Avatar"
import { Button } from "@/components/Buttons"
import { DateInput } from "@/components/DateInput"
import { Image } from "@/components/Image"
import { Modal } from "@/components/Modal"
import { toISODateString } from "@/date"
import { NoteTimeStamp } from "@/pages/recipe-detail/NoteTimestamp"
import { useScheduleRecipeCreate } from "@/queries/useScheduledRecipeCreate"
import { useScheduledRecipeDelete } from "@/queries/useScheduledRecipeDelete"
import { useScheduledRecipeUpdate } from "@/queries/useScheduledRecipeUpdate"
import { toast } from "@/toast"
import { colors } from "@/tokens.stylex"
import { recipeURL } from "@/urls"

const styles = stylex.create({
  link: {
    display: "flex",
    cursor: "pointer",
    alignItems: "center",
    gap: "0.75rem",
  },
  container: {
    minWidth: 0,
  },
  recipeItemContainer: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 2,
    fontSize: "1.125rem",
    lineHeight: 1.25,
  },
  archived: {
    textDecorationLine: "line-through",
  },
  author: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    color: colors.textMuted,
  },
  row: {
    marginTop: "0.375rem",
    display: "flex",
    alignItems: "center",
    gap: "0.375rem",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    color: colors.textMuted,
  },
  column: {
    marginTop: "1rem",
    display: "flex",
    flexDirection: "column",
    gap: "1.5rem",
  },
  scheduledRecipeEditModalColumn: {
    display: "flex",
    flexDirection: "column",
    alignItems: "center",
    gap: "0.5rem",
  },
  button: {
    width: "100%",
  },
  root: {
    flexDirection: "column",
    borderColor: "transparent",
    paddingBlock: "0.5rem",
    fontWeight: 400,
  },
  active: {
    backgroundColor: colors.normalActiveBg,
  },
  notActive: {
    backgroundColor: {
      default: colors.normalHoverBg,
      ":hover": colors.normalActiveBg,
    },
  },
  text: {
    display: "flex",
    alignItems: "center",
    gap: "0.375rem",
    color: colors.text,
  },
  dateOptionText: {
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    color: colors.textMuted,
  },
  rescheduleSectionRoot: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  grid: {
    display: "grid",
    gridTemplateColumns: "repeat(2, minmax(0, 1fr))",
    gap: "0.5rem",
  },
  rescheduleSectionRow: {
    display: "flex",
    gap: "0.5rem",
  },
  undoRemoveToastRoot: {
    display: "flex",
    alignItems: "center",
    gap: "0.75rem",
  },
  undoRemoveToastText: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 2,
    minWidth: 0,
  },
  undoRemoveToastButton: {
    flexShrink: 0,
  },
  removeButtonRoot: {
    gap: "0.25rem",
    borderColor: "transparent",
    backgroundColor: "transparent",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    fontWeight: 400,
    color: { default: colors.textMuted, ":hover": colors.danger },
  },
})

function formatScheduleDate(date: Date): string {
  return format(
    date,
    isSameYear(date, new Date()) ? "EEE, MMM d" : "EEE, MMM d, yyyy",
  )
}

function RecipeItem({
  sources,
  name,
  author,
  archived,
  to,
  createdAt,
  createdBy,
}: {
  sources: {
    url: string
    backgroundUrl: string | null
  } | null
  name: string
  author: string | null
  archived: boolean
  to: string
  createdAt: string
  createdBy: {
    readonly id: number | string
    readonly name: string
    readonly avatar_url: string
  } | null
}) {
  return (
    <Link to={to} {...stylex.props(styles.link)}>
      <Image
        sources={sources}
        width={80}
        height={80}
        rounded
        grayscale={archived}
        size="small"
      />
      <div {...stylex.props(styles.container)}>
        <div
          {...stylex.props(
            styles.recipeItemContainer,
            archived && styles.archived,
          )}
        >
          {name}
        </div>
        <div {...stylex.props(styles.author)}>{author}</div>
        {createdBy != null && (
          <div {...stylex.props(styles.row)}>
            <Avatar avatarURL={createdBy.avatar_url} size={20} />
            <span>
              {createdBy.name} · <NoteTimeStamp created={createdAt} />
            </span>
          </div>
        )}
      </div>
    </Link>
  )
}

export function ScheduledRecipeEditModal({
  scheduledId,
  recipeName,
  recipeAuthor,
  primaryImage,
  recipeId,
  date,
  archived,
  isOpen,
  onClose,
  createdAt,
  createdBy,
}: {
  readonly scheduledId: number
  readonly recipeId: number | string
  readonly recipeName: string
  readonly recipeAuthor: string | null
  readonly date: Date
  readonly archived: boolean
  readonly isOpen: boolean
  readonly onClose: (_: boolean) => void
  readonly createdAt: string
  readonly createdBy: {
    readonly id: number | string
    readonly name: string
    readonly avatar_url: string
  } | null
  readonly primaryImage: {
    url: string
    backgroundUrl: string | null
  } | null
}) {
  const to = recipeURL(recipeId, recipeName)

  return (
    <Modal
      isOpen={isOpen}
      onOpenChange={(change) => {
        onClose(change)
      }}
      title={formatScheduleDate(date)}
    >
      <div {...stylex.props(styles.column)}>
        <RecipeItem
          to={to}
          sources={primaryImage}
          archived={archived}
          name={recipeName}
          author={recipeAuthor}
          createdAt={createdAt}
          createdBy={createdBy}
        />

        <RescheduleSection
          onClose={() => {
            onClose(false)
          }}
          date={date}
          scheduledId={scheduledId}
        />

        <div {...stylex.props(styles.scheduledRecipeEditModalColumn)}>
          <Button
            size="normal"
            variant="primary"
            to={to}
            xstyle={styles.button}
          >
            View Recipe
          </Button>
          <RemoveButton
            scheduledId={scheduledId}
            recipeId={recipeId}
            recipeName={recipeName}
            recipeAuthor={recipeAuthor}
            primaryImage={primaryImage}
            date={date}
            onClose={() => {
              onClose(false)
            }}
          />
        </div>
      </div>
    </Modal>
  )
}

function DateOption({
  label,
  detail,
  onClick,
  active,
  disabled,
}: {
  label: React.ReactNode
  detail?: string
  onClick: () => void
  active?: boolean
  disabled?: boolean
}) {
  return (
    <Button
      onClick={onClick}
      active={active}
      disabled={disabled}
      xstyle={[
        styles.root,
        !disabled && (active ? styles.active : styles.notActive),
      ]}
    >
      <span {...stylex.props(styles.text)}>{label}</span>
      {detail != null && (
        <span {...stylex.props(styles.dateOptionText)}>{detail}</span>
      )}
    </Button>
  )
}

function RescheduleSection({
  onClose,
  date,
  scheduledId,
}: {
  onClose: () => void
  date: Date
  scheduledId: number
}) {
  const today = new Date()
  const [localDate, setLocalDate] = React.useState(
    toISODateString(max([date, today])),
  )
  const [showCustom, setShowCustom] = React.useState(false)
  const scheduledRecipeUpdate = useScheduledRecipeUpdate()
  const handleSave = ({ on }: { on: Date }) => {
    scheduledRecipeUpdate.mutate({
      scheduledRecipeId: scheduledId,
      update: {
        on,
      },
    })
    // assume it will work
    onClose()
  }
  const options = [
    { label: "Today", on: today },
    { label: "Tomorrow", on: addDays(today, 1) },
    { label: "Next Week", on: addWeeks(today, 1) },
  ]
  return (
    <div {...stylex.props(styles.rescheduleSectionRoot)}>
      <div {...stylex.props(styles.dateOptionText)}>Move to</div>
      <div {...stylex.props(styles.grid)}>
        {options.map(({ label, on }) => {
          return (
            <DateOption
              key={label}
              label={label}
              detail={format(
                on,
                isSameYear(on, today) ? "EEE MMM d" : "EEE MMM d, yyyy",
              )}
              disabled={scheduledRecipeUpdate.isPending || isSameDay(on, date)}
              onClick={() => {
                handleSave({ on })
              }}
            />
          )
        })}
        <DateOption
          label={
            <>
              <CalendarDays size={16} />
              Pick a Date…
            </>
          }
          active={showCustom}
          disabled={scheduledRecipeUpdate.isPending}
          onClick={() => {
            setShowCustom((s) => !s)
          }}
        />
      </div>
      {showCustom && (
        <div {...stylex.props(styles.rescheduleSectionRow)}>
          <DateInput
            value={localDate}
            min={toISODateString(today)}
            autoFocus
            onChange={(e) => {
              setLocalDate(e.target.value)
            }}
          />
          <Button
            variant="primary"
            disabled={
              scheduledRecipeUpdate.isPending ||
              localDate === "" ||
              isSameDay(parseISO(localDate), date)
            }
            onClick={() => {
              handleSave({ on: parseISO(localDate) })
            }}
          >
            Move
          </Button>
        </div>
      )}
    </div>
  )
}

function UndoRemoveToast({
  toastId,
  recipeId,
  recipeName,
  recipeAuthor,
  primaryImage,
  date,
}: {
  toastId: string
  recipeId: number | string
  recipeName: string
  recipeAuthor: string | null
  primaryImage: {
    url: string
    backgroundUrl: string | null
  } | null
  date: Date
}) {
  // Rendered by the app's Toaster so it outlives the modal.
  const scheduledRecipeCreate = useScheduleRecipeCreate()
  return (
    <div {...stylex.props(styles.undoRemoveToastRoot)}>
      <span {...stylex.props(styles.undoRemoveToastText)}>
        Removed {recipeName}
      </span>
      <Button
        size="small"
        xstyle={styles.undoRemoveToastButton}
        onClick={() => {
          toast.dismiss(toastId)
          scheduledRecipeCreate.mutate({
            recipeID: Number(recipeId),
            recipeName,
            on: toISODateString(date),
            recipeAuthor,
            recipePrimaryImage: primaryImage,
          })
        }}
      >
        Undo
      </Button>
    </div>
  )
}

function RemoveButton({
  scheduledId,
  recipeId,
  recipeName,
  recipeAuthor,
  primaryImage,
  date,
  onClose,
}: {
  scheduledId: number
  recipeId: number | string
  recipeName: string
  recipeAuthor: string | null
  primaryImage: {
    url: string
    backgroundUrl: string | null
  } | null
  date: Date
  onClose: () => void
}) {
  const scheduledRecipeDelete = useScheduledRecipeDelete()
  return (
    <Button
      size="normal"
      xstyle={styles.removeButtonRoot}
      onClick={() => {
        scheduledRecipeDelete.mutate({ scheduledRecipeId: scheduledId })
        onClose()
        toast(
          (t) => (
            <UndoRemoveToast
              toastId={t.id}
              recipeId={recipeId}
              recipeName={recipeName}
              recipeAuthor={recipeAuthor}
              primaryImage={primaryImage}
              date={date}
            />
          ),
          { duration: 6000 },
        )
      }}
    >
      <Trash2 size={14} />
      Remove from Schedule
    </Button>
  )
}
