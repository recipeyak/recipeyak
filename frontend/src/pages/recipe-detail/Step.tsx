// https://github.com/react-dnd/react-dnd/tree/4d37ad5072ce8fb6a488a8672d5700676e643817/packages/documentation/examples/04%20Sortable/Simple

// BSD License

// Copyright (c) 2015, Facebook, Inc. All rights reserved.

// Redistribution and use in source and binary forms, with or without modification,
// are permitted provided that the following conditions are met:

//  * Redistributions of source code must retain the above copyright notice, this
//    list of conditions and the following disclaimer.

//  * Redistributions in binary form must reproduce the above copyright notice,
//    this list of conditions and the following disclaimer in the documentation
//    and/or other materials provided with the distribution.

//  * Neither the name Facebook nor the names of its contributors may be used to
//    endorse or promote products derived from this software without specific
//    prior written permission.

// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
// ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
// WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
// DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
// ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
// (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
// LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
// ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
// SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

import * as stylex from "@stylexjs/stylex"
import {
  CornerRightDown,
  CornerRightUp,
  Ellipsis,
  GripVertical,
  MoveDown,
  MoveUp,
  Pencil,
  Trash,
} from "lucide-react"
import { useCallback, useRef, useState } from "react"
import { useFocusVisible } from "react-aria"
import { Menu, MenuTrigger, PressEvent, Separator } from "react-aria-components"
import { useDrag, useDrop } from "react-dnd"

import { Button } from "@/components/Buttons"
import { focusVisibleStyles } from "@/components/ButtonStyles"
import { BetterLabel } from "@/components/Label"
import { Markdown } from "@/components/Markdown"
import { MenuItem } from "@/components/MenuItem"
import { MenuPopover } from "@/components/MenuPopover"
import { Textarea } from "@/components/Textarea"
import { DragDrop, handleDndHover } from "@/dragDrop"
import { useStepCreate } from "@/queries/useStepCreate"
import { useStepDelete } from "@/queries/useStepDelete"
import { useStepUpdate } from "@/queries/useStepUpdate"
import { colors } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    cursor: "pointer",
    borderRadius: "0.25rem",
    borderStyle: "none",
    backgroundColor: "unset",
    outlineWidth: "2px",
    outlineStyle: "solid",
    outlineColor: "transparent",
    outlineOffset: "2px",
  },
  ellipsis: {
    color: colors.text,
  },
  step: {
    marginBottom: "0.75rem",
  },
  dragging: {
    opacity: 0,
  },
  stepHeader: {
    display: "flex",
    justifyContent: "space-between",
  },
  stepTitle: {
    display: "flex",
    alignItems: "center",
  },
  gripVertical: {
    marginLeft: "-0.25rem",
    cursor: "move",
    paddingRight: "0.25rem",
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
  form: {
    display: "flex",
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
  editingEnabled: {
    cursor: "pointer",
  },
})

export function MoreButton() {
  // We don't want focus rings to appear on non-keyboard devices like iOS, so
  // we have to do some JS land stuff
  const { isFocusVisible } = useFocusVisible()
  return (
    <Button
      size="small"
      variant="nostyle"
      xstyle={[styles.root, focusVisibleStyles(isFocusVisible)]}
    >
      <Ellipsis {...stylex.props(styles.ellipsis)} size={20} />
    </Button>
  )
}

interface IStepProps {
  readonly index: number
  readonly stepId: number
  readonly recipeID: number
  readonly text: string
  readonly move: (_: { from: number; to: number }) => void
  readonly completeMove: (_: { id: number }) => void
  readonly isEditing: boolean
}

export function Step({
  stepId,
  recipeID: recipeId,
  text,
  index,
  move,
  isEditing,
  completeMove,
  getAfterNextPosition,
  getBeforePreviousPosition,
  getNextPosition,
  getPreviousPosition,
}: IStepProps & {
  getAfterNextPosition: () => string
  getBeforePreviousPosition: () => string
  getNextPosition: () => string
  getPreviousPosition: () => string
}) {
  const [isEditingStep, setIsEditingStep] = useState(false)
  const ref = useRef<HTMLDivElement>(null)

  const [, drop] = useDrop({
    accept: DragDrop.STEP,
    hover: handleDndHover({ ref, index, move }),
  })

  const [{ isDragging }, drag, preview] = useDrag({
    type: DragDrop.STEP,
    item: {
      index,
    },
    canDrag() {
      return isEditing
    },
    end: () => {
      completeMove({ id: stepId })
    },
    collect: (monitor) => ({
      isDragging: monitor.isDragging(),
    }),
  })

  preview(drop(ref))
  const dragRef = useCallback(
    (el: HTMLLabelElement | null) => {
      drag(el)
    },
    [drag],
  )

  return (
    <div
      ref={isEditing ? ref : undefined}
      {...stylex.props(styles.step, isDragging && styles.dragging)}
    >
      <div {...stylex.props(styles.stepHeader)}>
        <div {...stylex.props(styles.stepTitle)}>
          {isEditing && (
            <GripVertical size={18} {...stylex.props(styles.gripVertical)} />
          )}
          <BetterLabel
            ref={isEditing ? dragRef : undefined}
            cursor={isEditing ? "move" : undefined}
          >
            Step {index + 1}
          </BetterLabel>
        </div>

        {isEditing && (
          <StepEditMenu
            recipeId={recipeId}
            stepId={stepId}
            onEdit={() => {
              setIsEditingStep(true)
            }}
            getAfterNextPosition={getAfterNextPosition}
            getBeforePreviousPosition={getBeforePreviousPosition}
            getNextPosition={getNextPosition}
            getPreviousPosition={getPreviousPosition}
          />
        )}
      </div>
      <StepBody
        stepId={stepId}
        editingEnabled={isEditing}
        recipeID={recipeId}
        text={text}
        isEditingStep={isEditingStep}
        setIsEditingStep={setIsEditingStep}
      />
    </div>
  )
}

function StepEditMenu({
  recipeId,
  stepId,
  getAfterNextPosition,
  getBeforePreviousPosition,
  getNextPosition,
  getPreviousPosition,
  onEdit,
}: {
  recipeId: number
  stepId: number
  onEdit: () => void
  getAfterNextPosition: () => string
  getBeforePreviousPosition: () => string
  getNextPosition: () => string
  getPreviousPosition: () => string
}) {
  const remove = useStepDelete()
  const update = useStepUpdate()
  const addStep = useStepCreate()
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
          Edit Step… <Pencil size={14} />
        </>
      ),
      onAction: () => {
        onEdit()
      },
    },
    {
      type: "seperator",
    },
    {
      type: "action",
      id: "add above",
      label: (
        <>
          Add Step Above… <CornerRightUp size={16} />
        </>
      ),
      onAction: () => {
        const position = getPreviousPosition()
        addStep.mutate({
          recipeId,
          step: "new step",
          position,
        })
      },
    },
    {
      type: "action",
      id: "add below",
      label: (
        <>
          Add Step Below… <CornerRightDown size={16} />
        </>
      ),
      onAction: () => {
        const position = getNextPosition()
        addStep.mutate({
          recipeId,
          step: "new step",
          position,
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
        update.mutate({
          recipeId,
          stepId,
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
        update.mutate({
          recipeId,
          stepId,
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
          Delete Step <Trash size={16} />
        </>
      ),
      onAction: () => {
        remove.mutate({ recipeId, stepId })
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

export function StepView({ text }: { text: string }) {
  return <Markdown>{text}</Markdown>
}

function StepBody({
  recipeID,
  text: propText,
  stepId,
  editingEnabled,
  setIsEditingStep,
  isEditingStep,
}: {
  readonly stepId: number
  readonly text: string
  readonly recipeID: number
  readonly editingEnabled: boolean
  setIsEditingStep: (_: boolean) => void
  isEditingStep: boolean
}) {
  const [text, setText] = useState(propText)
  const remove = useStepDelete()
  const update = useStepUpdate()

  const handleCancel = () => {
    setIsEditingStep(false)
    setText(propText)
  }

  const updateStep = (e?: { preventDefault?: () => void } | PressEvent) => {
    if (e && "preventDefault" in e) {
      e?.preventDefault?.()
    }

    // if the text is empty, we should just delete the item instead of updating
    if (text === "") {
      removeStep()
    } else {
      update.mutate(
        {
          recipeId: recipeID,
          stepId,
          update: {
            text,
          },
        },
        {
          onSuccess: () => {
            setIsEditingStep(false)
          },
        },
      )
    }
  }

  const removeStep = () => {
    remove.mutate({ recipeId: recipeID, stepId })
  }

  const inner = isEditingStep ? (
    <form {...stylex.props(styles.form)}>
      <Textarea
        autoFocus
        onChange={(e) => {
          setText(e.target.value)
        }}
        onKeyPress={(e) => {
          if (text === "") {
            return
          }
          if (e.metaKey && e.key === "Enter") {
            updateStep(e)
          }
        }}
        defaultValue={text}
        placeholder="Add you text here"
        name="text"
      />
      <div {...stylex.props(styles.editFooter)}>
        <div {...stylex.props(styles.editActions)}>
          <Button size="small" onClick={handleCancel}>
            Cancel
          </Button>
          <Button
            variant="primary"
            size="small"
            onClick={updateStep}
            loading={update.isPending}
          >
            Update Step
          </Button>
        </div>
      </div>
    </form>
  ) : (
    <StepView text={text} />
  )

  return (
    <div {...stylex.props(editingEnabled && styles.editingEnabled)}>
      {inner}
    </div>
  )
}
