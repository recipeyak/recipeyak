import * as stylex from "@stylexjs/stylex"
import React, { useState } from "react"

import { Button } from "@/components/Buttons"
import { CheckBox } from "@/components/Checkbox"
import { TextInput } from "@/components/TextInput"
import { AddSectionForm } from "@/pages/recipe-detail/AddSectionForm"
import { useIngredientCreate } from "@/queries/useIngredientCreate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  fields: {
    marginBottom: "0.5rem",
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  quantityAndName: {
    display: "flex",
    flexDirection: "row",
    gap: "0.5rem",
  },
  textInput: {
    width: "66.666667%",
  },
  error: {
    fontSize: fontSizes.base,
    lineHeight: lineHeights.base,
    color: colors.danger,
  },
  label: {
    marginBottom: "0.5rem",
    display: "flex",
    cursor: "pointer",
    alignItems: "center",
  },
  checkBox: {
    marginRight: "0.5rem",
  },
  footer: {
    display: "flex",
    justifyContent: "space-between",
  },
  actions: {
    display: "flex",
    gap: "0.5rem",
  },
})

function AddIngredientForm({
  recipeId,
  onCancel,
  onChangeSection,
  newPosition,
}: {
  readonly onCancel: () => void
  readonly recipeId: number
  readonly onChangeSection: () => void
  readonly newPosition: string
}) {
  const [quantity, setQuantity] = useState("")
  const [name, setName] = useState("")
  const [description, setDescription] = useState("")
  const [optional, setOptional] = useState(false)

  const setEmptyState = () => {
    setQuantity("")
    setName("")
    setDescription("")
    setOptional(false)
  }

  const cancelAddIngredient = () => {
    onCancel()
    setEmptyState()
  }

  const createIngredient = useIngredientCreate()

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    createIngredient.mutate(
      {
        recipeId,
        payload: {
          quantity,
          name,
          description,
          position: newPosition,
          optional,
        },
      },
      {
        onSuccess: () => {
          setEmptyState()
          focusFirstInput()
        },
      },
    )
  }

  const addDisabled = quantity === "" && name === ""

  return (
    <form onSubmit={handleSubmit}>
      <div {...stylex.props(styles.fields)}>
        <div {...stylex.props(styles.quantityAndName)}>
          <TextInput
            autoCapitalize="none"
            id="firstinput"
            onChange={(e) => {
              setQuantity(e.target.value)
            }}
            value={quantity}
            error={createIngredient.isError}
            placeholder="3 lbs"
            xstyle={styles.textInput}
          />
          <TextInput
            autoCapitalize="none"
            onChange={(e) => {
              setName(e.target.value)
            }}
            value={name}
            error={createIngredient.isError}
            placeholder="tomato"
            xstyle={styles.textInput}
          />
        </div>
        <div>
          <TextInput
            autoCapitalize="none"
            onChange={(e) => {
              setDescription(e.target.value)
            }}
            value={description}
            error={createIngredient.isError}
            placeholder="diced at 3cm"
          />
          {createIngredient.isError ? (
            // oxlint-disable-next-line react/forbid-elements
            <p {...stylex.props(styles.error)}>
              A recipe needs at least one ingredient
            </p>
          ) : null}
        </div>
      </div>

      <label {...stylex.props(styles.label)}>
        <CheckBox
          onChange={() => {
            setOptional((prev) => !prev)
          }}
          checked={optional}
          xstyle={styles.checkBox}
        />
        Optional
      </label>
      <div {...stylex.props(styles.footer)}>
        <Button size="small" type="button" onClick={onChangeSection}>
          Switch to Section
        </Button>
        <div {...stylex.props(styles.actions)}>
          <Button onClick={cancelAddIngredient} size="small" type="button">
            Cancel
          </Button>
          <Button
            variant="primary"
            disabled={addDisabled}
            size="small"
            type="submit"
            aria-label="add ingredient"
            loading={createIngredient.isPending}
          >
            Add Ingredient
          </Button>
        </div>
      </div>
    </form>
  )
}

export default function AddIngredient({
  recipeId,
  onCancel,
  newPosition,
}: {
  readonly onCancel: () => void
  readonly recipeId: number
  readonly newPosition: string
}) {
  const [showAddSection, setShowAddSection] = React.useState(false)
  const toggleShowAddSection = () => {
    setShowAddSection((p) => !p)
  }

  if (showAddSection) {
    return (
      <AddSectionForm
        recipeId={recipeId}
        toggleShowAddSection={toggleShowAddSection}
        onCancel={onCancel}
        newPosition={newPosition}
      />
    )
  }
  return (
    <AddIngredientForm
      recipeId={recipeId}
      onCancel={onCancel}
      onChangeSection={toggleShowAddSection}
      newPosition={newPosition}
    />
  )
}

function focusFirstInput() {
  const el = document.getElementById("firstinput")
  el?.focus()
}
