import * as stylex from "@stylexjs/stylex"
import { useState } from "react"

import { Button } from "@/components/Buttons"
import { BetterLabel } from "@/components/Label"
import { Textarea } from "@/components/Textarea"
import { useStepCreate } from "@/queries/useStepCreate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  error: {
    fontSize: fontSizes.base,
    lineHeight: lineHeights.base,
    color: colors.danger,
  },
  actions: {
    display: "flex",
    justifyContent: "flex-end",
    gap: "0.5rem",
  },
})

interface IAddStepProps {
  readonly recipeId: number
  readonly index: number
  readonly position: string
  readonly onCancel: () => void
}

function AddStep({ recipeId, onCancel, index, position }: IAddStepProps) {
  const [step, setStep] = useState("")
  const addStep = useStepCreate()
  const addStepToRecipe = () => {
    addStep.mutate(
      {
        recipeId,
        step,
        position,
      },
      {
        onSuccess: () => {
          setStep("")
        },
      },
    )
  }

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        if (step === "") {
          return
        }
        addStepToRecipe()
      }}
      {...stylex.props(styles.root)}
    >
      <div {...stylex.props(styles.root)}>
        <BetterLabel>Step {index}</BetterLabel>
        <Textarea
          onChange={(e) => {
            setStep(e.target.value)
          }}
          onKeyPress={(e) => {
            if (step === "") {
              return
            }
            if (e.metaKey && e.key === "Enter") {
              e.preventDefault()
              addStepToRecipe()
            }
          }}
          value={step}
          isError={!!addStep.error}
          placeholder="Add a step..."
          name="step"
        />
        {addStep.error ? (
          // oxlint-disable-next-line react/forbid-elements
          <p {...stylex.props(styles.error)}>A step is required</p>
        ) : null}
      </div>
      <div {...stylex.props(styles.actions)}>
        <Button onClick={onCancel} size="small" type="button">
          Cancel
        </Button>
        <Button
          variant="primary"
          size="small"
          disabled={step === ""}
          type="submit"
          aria-label="add step"
          loading={addStep.isPending}
        >
          Add Step
        </Button>
      </div>
    </form>
  )
}

export default AddStep
