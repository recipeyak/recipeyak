import * as stylex from "@stylexjs/stylex"
import {
  CornerRightDown,
  CornerRightUp,
  GripVertical,
  MoveDown,
  MoveUp,
  Pencil,
  Trash,
} from "lucide-react"
import React, { useState } from "react"
import { Menu, MenuTrigger, Separator } from "react-aria-components"
import { useDrag, useDrop } from "react-dnd"

import { Button } from "@/components/Buttons"
import { MenuItem } from "@/components/MenuItem"
import { MenuPopover } from "@/components/MenuPopover"
import { TextInput } from "@/components/TextInput"
import { DragDrop, handleDndHover } from "@/dragDrop"
import { MoreButton } from "@/pages/recipe-detail/Step"
import { useIngredientCreate } from "@/queries/useIngredientCreate"
import { useSectionCreate } from "@/queries/useSectionCreate"
import { useSectionDelete } from "@/queries/useSectionDelete"
import { useSectionUpdate } from "@/queries/useSectionUpdate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  form: {
    display: "flex",
    width: "100%",
    flexDirection: "column",
    gap: "0.5rem",
  },
  editFooter: {
    display: "flex",
    justifyContent: "flex-end",
  },
  editActions: {
    display: "flex",
    gap: "0.5rem",
  },
  sectionTitleRow: {
    display: "flex",
    alignItems: "center",
    gap: "0.25rem",
  },
  gripVertical: {
    cursor: "move",
  },
  item: {
    marginTop: "0.5rem",
    display: "flex",
    cursor: "auto",
    userSelect: "text",
    alignItems: "flex-start",
    justifyContent: "space-between",
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    fontWeight: 700,
  },
  dragging: {
    opacity: 0,
  },
  menu: {
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  divider: {
    marginBlock: "0.25rem",
    height: "1px",
    backgroundColor: colors.border,
  },
})

export function Section({
  index,
  sectionId,
  recipeId,
  title,
  move,
  isEditing: editingEnabled,
  completeMove,
  getAfterNextPosition,
  getBeforePreviousPosition,
  getNextPosition,
  getPreviousPosition,
}: {
  readonly index: number
  readonly recipeId: number
  readonly sectionId: number
  readonly title: string
  readonly isEditing: boolean
  readonly move: ({
    from,
    to,
  }: {
    readonly from: number
    readonly to: number
  }) => void
  readonly completeMove: ({
    kind,
    id,
  }: {
    readonly kind: "section"
    readonly id: number
  }) => void
  getAfterNextPosition: () => string
  getBeforePreviousPosition: () => string
  getNextPosition: () => string
  getPreviousPosition: () => string
}) {
  const updateSection = useSectionUpdate()
  const ref = React.useRef<HTMLLIElement>(null)
  const [localTitle, setLocalTitle] = useState(title)
  const [isEditing, setIsEditing] = useState(false)

  const handleCancel = () => {
    setLocalTitle(title)
    setIsEditing(false)
  }
  const [, drop] = useDrop({
    accept: [DragDrop.SECTION, DragDrop.INGREDIENT],
    hover: handleDndHover({
      ref,
      index,
      move,
    }),
  })

  const [{ isDragging }, drag, preview] = useDrag({
    type: DragDrop.SECTION,
    canDrag() {
      return editingEnabled
    },
    item: {
      index,
    },
    end: () => {
      completeMove({ kind: "section", id: sectionId })
    },
    collect: (monitor) => ({
      isDragging: monitor.isDragging(),
    }),
  })

  preview(drag(drop(ref)))

  const addDisabled = localTitle === ""

  const inner = isEditing ? (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        updateSection.mutate(
          {
            recipeId,
            sectionId,
            update: {
              title: localTitle,
            },
          },
          {
            onSuccess: () => {
              setIsEditing(false)
            },
          },
        )
      }}
      {...stylex.props(styles.form)}
    >
      <TextInput
        autoCapitalize="none"
        onChange={(e) => {
          setLocalTitle(e.target.value)
        }}
        autoFocus
        value={localTitle}
        placeholder="for the sauce"
        name="section title"
      />
      <div {...stylex.props(styles.editFooter)}>
        <div {...stylex.props(styles.editActions)}>
          <Button onClick={handleCancel} size="small" type="button">
            Cancel
          </Button>
          <Button
            variant="primary"
            disabled={addDisabled}
            size="small"
            type="submit"
            loading={updateSection.isPending}
          >
            Update Section
          </Button>
        </div>
      </div>
      {updateSection.isError && <div>error adding ingredient</div>}
    </form>
  ) : (
    <div {...stylex.props(styles.sectionTitleRow)}>
      {editingEnabled && (
        <GripVertical size={18} {...stylex.props(styles.gripVertical)} />
      )}
      <span>{title}</span>
    </div>
  )

  return (
    <li
      ref={editingEnabled ? ref : undefined}
      {...stylex.props(styles.item, isDragging && styles.dragging)}
    >
      {inner}
      {editingEnabled && (
        <SectionEditMenu
          recipeId={recipeId}
          sectionId={sectionId}
          onEdit={() => {
            setIsEditing(true)
          }}
          getAfterNextPosition={getAfterNextPosition}
          getBeforePreviousPosition={getBeforePreviousPosition}
          getNextPosition={getNextPosition}
          getPreviousPosition={getPreviousPosition}
        />
      )}
    </li>
  )
}

function SectionEditMenu({
  sectionId,
  recipeId,
  onEdit,
  getAfterNextPosition,
  getBeforePreviousPosition,
  getNextPosition,
  getPreviousPosition,
}: {
  recipeId: number
  sectionId: number
  onEdit: () => void
  getAfterNextPosition: () => string
  getBeforePreviousPosition: () => string
  getNextPosition: () => string
  getPreviousPosition: () => string
}) {
  const sectionRemove = useSectionDelete()
  const sectionUpdate = useSectionUpdate()
  const sectionCreate = useSectionCreate()
  const ingredientCreate = useIngredientCreate()
  const actions: Array<
    | {
        type: "action"
        id: string
        label: React.ReactNode
        onAction: () => void
        isDestructive?: boolean
      }
    | {
        type: "seperator"
      }
  > = [
    {
      type: "action",
      id: "edit",
      label: (
        <>
          Edit Section… <Pencil size={14} />
        </>
      ),
      onAction: () => {
        onEdit()
      },
    },
    {
      type: "action",
      id: "add ingredient above",
      label: (
        <>
          Add Ingredient Above… <CornerRightUp size={16} />
        </>
      ),
      onAction: () => {
        const position = getPreviousPosition()
        ingredientCreate.mutate({
          recipeId,
          payload: {
            position,
            quantity: "",
            name: "new ingredient",
            description: "",
            optional: false,
          },
        })
      },
    },
    {
      type: "action",
      id: "add ingredient below",
      label: (
        <>
          Add Ingredient Below… <CornerRightDown size={16} />
        </>
      ),
      onAction: () => {
        const position = getNextPosition()
        ingredientCreate.mutate({
          recipeId,
          payload: {
            position,
            quantity: "",
            name: "new ingredient",
            description: "",
            optional: false,
          },
        })
      },
    },
    {
      type: "seperator",
    },
    {
      type: "seperator",
    },
    {
      type: "action",
      id: "add above",
      label: (
        <>
          Add Section Above… <CornerRightUp size={16} />
        </>
      ),
      onAction: () => {
        const position = getPreviousPosition()
        sectionCreate.mutate({
          recipeId,
          payload: {
            position,
            title: "new section",
          },
        })
      },
    },
    {
      type: "action",
      id: "add below",
      label: (
        <>
          Add Section Below… <CornerRightDown size={16} />
        </>
      ),
      onAction: () => {
        const position = getNextPosition()
        sectionCreate.mutate({
          recipeId,
          payload: {
            position,
            title: "new section",
          },
        })
      },
    },
    {
      type: "seperator",
    },
    {
      type: "action",
      id: "move up",
      label: (
        <>
          Move Up <MoveUp size={16} />
        </>
      ),
      onAction: () => {
        const position = getBeforePreviousPosition()
        sectionUpdate.mutate({
          recipeId,
          sectionId,
          update: { position },
        })
      },
    },
    {
      type: "action",
      id: "move down",
      label: (
        <>
          Move Down <MoveDown size={16} />
        </>
      ),
      onAction: () => {
        const position = getAfterNextPosition()
        sectionUpdate.mutate({
          recipeId,
          sectionId,
          update: { position },
        })
      },
    },
    {
      type: "seperator",
    },
    {
      type: "action",
      id: "delete",
      isDestructive: true,
      label: (
        <>
          Delete Section <Trash size={16} />
        </>
      ),
      onAction: () => {
        sectionRemove.mutate({ recipeId, sectionId })
      },
    },
  ]
  return (
    <MenuTrigger>
      <MoreButton />
      <MenuPopover>
        <Menu
          {...stylex.props(styles.menu)}
          onAction={(actionId) => {
            const action = actions.find(
              (x) => x.type === "action" && x.id === actionId,
            )
            if (action?.type === "action") {
              action.onAction()
            }
          }}
        >
          {actions.map((action, idx) => {
            if (action.type === "seperator") {
              return (
                <Separator
                  key={"sep" + idx}
                  {...stylex.props(styles.divider)}
                />
              )
            } else {
              return (
                <MenuItem
                  id={action.id}
                  key={action.id}
                  isDestructive={action.isDestructive}
                >
                  {action.label}
                </MenuItem>
              )
            }
          })}
        </Menu>
      </MenuPopover>
    </MenuTrigger>
  )
}
