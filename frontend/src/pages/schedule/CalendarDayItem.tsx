import * as stylex from "@stylexjs/stylex"
import React, { useState } from "react"
import { useDrag, useFocusVisible } from "react-aria"
import { Link } from "react-router-dom"

import { Image } from "@/components/Image"
import { isInsideChangeWindow } from "@/date"
import { DragDrop } from "@/dragDrop"
import { ScheduledRecipeEditModal } from "@/pages/schedule/ScheduledRecipeEditModal"
import { fontSizes, palette } from "@/tokens.stylex"
import { recipeURL } from "@/urls"
import { useGlobalEvent } from "@/useGlobalEvent"

const styles = stylex.create({
  visible: {
    visibility: "visible",
  },
  notVisible: {
    visibility: "hidden",
  },
  link: {
    display: "flex",
    width: "100%",
    alignItems: "center",
    gap: "0.5rem",
    borderRadius: "0.375rem",
  },
  focusVisible: {
    outlineStyle: { default: null, ":focus-visible": "solid" },
    outlineWidth: { default: null, ":focus-visible": "2px" },
    outlineOffset: { default: null, ":focus-visible": "-2px" },
    outlineColor: { default: null, ":focus-visible": palette.focusRing },
  },
  notFocusVisible: {
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  recipeName: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 3,
    textOverflow: "ellipsis",
    overflowWrap: "break-word",
    fontSize: fontSizes.sm,
    lineHeight: 1.25,
    fontWeight: 600,
  },
  archived: {
    textDecorationLine: "line-through",
  },
})

interface ICalendarItemProps {
  readonly remove: () => void
  readonly date: Date
  readonly recipeID: number | string
  readonly recipeName: string
  readonly recipeAuthor: string | null
  readonly archived: boolean
  readonly scheduledId: number
  readonly createdAt: string
  readonly createdBy: {
    readonly id: number | string
    readonly name: string
    readonly avatar_url: string
  } | null
  readonly primaryImage: {
    readonly url: string
    readonly backgroundUrl: string | null
  } | null
}

export function CalendarItem({
  date,
  remove,
  recipeName,
  recipeAuthor,
  recipeID,
  primaryImage,
  scheduledId,
  archived,
  createdAt,
  createdBy,
}: ICalendarItemProps) {
  const ref = React.useRef<HTMLLIElement>(null)
  const [show, setShow] = useState(false)

  const handleKeyPress = (e: KeyboardEvent) => {
    if (!ref.current?.matches(":hover")) {
      return
    }

    if (!isInsideChangeWindow(date)) {
      return
    }

    if (e.key === "#" || e.key === "Delete" || e.key === "Backspace") {
      remove()
    }
  }

  const dragItem: ICalendarDragItem = {
    type: DragDrop.CAL_RECIPE,
    recipeID,
    scheduledId,
    date,
  }

  const { dragProps, isDragging } = useDrag({
    getItems() {
      return [
        {
          "recipeyak/scheduled-recipe": JSON.stringify(dragItem),
        },
      ]
    },
  })

  const visibility =
    isDragging && isInsideChangeWindow(date) ? "hidden" : "visible"

  useGlobalEvent({ keyUp: handleKeyPress })

  const { isFocusVisible } = useFocusVisible()

  return (
    <>
      <li
        ref={ref}
        {...dragProps}
        {...stylex.props(
          visibility === "visible" ? styles.visible : styles.notVisible,
        )}
      >
        <Link
          {...stylex.props(
            styles.link,
            isFocusVisible ? styles.focusVisible : styles.notFocusVisible,
          )}
          to={recipeURL(recipeID, recipeName)}
          onClick={(e) => {
            if (e.shiftKey || e.metaKey) {
              return
            }
            e.preventDefault()
            setShow(true)
          }}
        >
          <Image
            width={25}
            height={25}
            size="small"
            sources={primaryImage}
            grayscale={archived}
            rounded
          />
          <div
            {...stylex.props(styles.recipeName, archived && styles.archived)}
          >
            {recipeName}
          </div>
        </Link>
      </li>
      <ScheduledRecipeEditModal
        isOpen={show}
        scheduledId={scheduledId}
        createdAt={createdAt}
        createdBy={createdBy}
        recipeName={recipeName}
        recipeAuthor={recipeAuthor}
        archived={archived}
        primaryImage={primaryImage}
        recipeId={recipeID}
        date={date}
        onClose={(change) => {
          setShow(change)
        }}
      />
    </>
  )
}

export interface ICalendarDragItem extends Pick<
  ICalendarItemProps,
  "recipeID" | "scheduledId" | "date"
> {
  readonly type: DragDrop.CAL_RECIPE
}
