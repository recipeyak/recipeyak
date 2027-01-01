import * as stylex from "@stylexjs/stylex"
import { usePresence } from "ably/react"
import { useState } from "react"

import { Button } from "@/components/Buttons"
import { getInitialIngredients } from "@/ingredients"
import { IngredientViewContent } from "@/pages/recipe-detail/IngredientView"
import { Note } from "@/pages/recipe-detail/Notes"
import { RecipeSource } from "@/pages/recipe-detail/RecipeSource"
import { StepView } from "@/pages/recipe-detail/Step"
import { useCookChecklistUpdate } from "@/queries/useCookChecklistUpdate"
import { PickVariant } from "@/queries/useQueryUtilTypes"
import { RecipeFetchResponse as Recipe } from "@/queries/useRecipeFetch"
import { notEmpty } from "@/text"
import { breakpoints, colors } from "@/tokens.stylex"
import { recipeURL } from "@/urls"
import { useTeamChannel } from "@/useTeamChannel"
import { useUser } from "@/useUser"

const styles = stylex.create({
  text: {
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
    fontWeight: 700,
  },
  label: {
    display: "flex",
    minHeight: "44px",
    width: "100%",
    cursor: "pointer",
    alignItems: "flex-start",
    gap: "0.5rem",
    paddingBlock: "0.25rem",
  },
  input: {
    marginTop: "0.25rem",
    height: "1.25rem",
    width: "1.25rem",
    flexShrink: 0,
    accentColor: colors.primary,
  },
  done: {
    userSelect: "text",
    color: colors.textMuted,
    textDecorationLine: "line-through",
  },
  notDone: {
    userSelect: "text",
  },
  column: {
    display: "flex",
    flexDirection: "column",
  },
  root: {
    position: "fixed",
    insetInline: 0,
    bottom: { default: "3.5rem", [breakpoints.sm]: 0 },
    top: 0,
    zIndex: 20,
    alignItems: "center",
    justifyContent: "center",
    backgroundColor: colors.background,
  },
  container: {
    paddingInline: "1.25rem",
  },
  cookingFullscreenColumn: {
    marginInline: "auto",
    marginTop: "0.5rem",
    display: "flex",
    minWidth: "min(600px,100%)",
    maxWidth: "1000px",
    flexDirection: "column",
    gap: "0.5rem",
    paddingBottom: "0.5rem",
    fontSize: "1.125rem",
    lineHeight: "1.75rem",
  },
  cookingFullscreenContainer: {
    cursor: "auto",
    userSelect: "text",
  },
  grid: {
    display: "grid",
    gridTemplateColumns: {
      default: "repeat(1, minmax(0, 1fr))",
      [breakpoints.md]: "minmax(350px,3fr) 5fr",
    },
    gap: "0.5rem",
  },
  row: {
    position: "sticky",
    insetInline: 0,
    bottom: 0,
    zIndex: 20,
    display: "flex",
    justifyContent: "space-around",
  },
  cookingFullscreenRow: {
    display: "flex",
    alignItems: "center",
    gap: "1rem",
    borderRadius: "0.25rem",
    borderWidth: "thin",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.background,
    paddingInline: "1rem",
    paddingBlock: "0.25rem",
  },
})

type Ingredient = Recipe["ingredients"][number]
type Step = Recipe["steps"][number]
type Note = PickVariant<Recipe["timelineItems"][number], "note">

function Ingredients({
  ingredients,
  recipeId,
  sections,
  checkedIngredients,
}: {
  ingredients: readonly Ingredient[]
  recipeId: number
  checkedIngredients: Readonly<Record<number, boolean>>
  readonly sections: readonly {
    readonly id: number
    readonly title: string
    readonly position: string
  }[]
}) {
  const mutation = useCookChecklistUpdate({ recipeId })
  const combined = getInitialIngredients({ sections, ingredients })

  return (
    <div>
      {combined.map((ingredientOrSection) => {
        if (ingredientOrSection.kind === "section") {
          return (
            <div
              key={`section-${ingredientOrSection.item.id}`}
              {...stylex.props(styles.text)}
            >
              {ingredientOrSection.item.title}
            </div>
          )
        }
        const i = ingredientOrSection.item
        const isDone = checkedIngredients[i.id] ?? false
        return (
          // Whole row is the label so the touch target spans the full width
          <label
            key={`ingredient-${i.id}`}
            htmlFor={`ingredient-${i.id}`}
            // oxlint-disable-next-line local/no-restricted-syntax
            style={{ fontSize: "18px" }}
            {...stylex.props(styles.label)}
          >
            {/* oxlint-disable-next-line react/forbid-elements */}
            <input
              id={`ingredient-${i.id}`}
              type="checkbox"
              checked={isDone}
              onChange={(e) => {
                mutation.mutate({
                  checked: e.target.checked,
                  ingredientId: i.id,
                })
              }}
              {...stylex.props(styles.input)}
            />
            <span {...stylex.props(isDone ? styles.done : styles.notDone)}>
              <IngredientViewContent
                quantity={i.quantity}
                description={i.description}
                name={i.name}
                optional={i.optional}
              />
            </span>
          </label>
        )
      })}
    </div>
  )
}
function Steps({ steps }: { steps: readonly Step[] }) {
  const [selectedStep, setSelectedStep] = useState<number | undefined>()
  return (
    <div id="steps">
      {steps.map((i, idx) => {
        const isSelected = i.id === selectedStep
        return (
          <div
            key={i.id}
            onClick={() => {
              setSelectedStep(i.id)
            }}
            // oxlint-disable-next-line local/no-restricted-syntax
            style={{
              fontSize: "18px",
              gap: "0.125rem",
              fontWeight: isSelected ? "500" : undefined,
              paddingBottom: "1rem",
            }}
            {...stylex.props(styles.column)}
          >
            <div
              // oxlint-disable-next-line local/no-restricted-syntax
              style={{
                fontSize: "14px",
                fontWeight: isSelected ? "font-bold" : "500",
                textDecoration: isSelected ? "underline" : undefined,
                textUnderlineOffset: "0.25rem",
              }}
            >
              Step {idx + 1}
            </div>
            <StepView text={i.text} />
          </div>
        )
      })}
    </div>
  )
}
function Notes({
  notes,
  recipeId,
}: {
  notes: readonly Note[]
  recipeId: number
}) {
  if (notes.length === 0) {
    return <div id="notes">no notes</div>
  }
  return (
    <div id="notes">
      {notes.map((note) => (
        <Note
          key={note.id}
          note={note}
          recipeId={recipeId}
          openImage={() => {}}
        />
      ))}
    </div>
  )
}

function TabAnchor({
  children,
  href,
}: {
  children: React.ReactNode
  href: string
}) {
  return (
    <a
      // oxlint-disable-next-line local/no-restricted-syntax
      style={{
        textUnderlineOffset: "0.25rem",
        fontWeight: "500",
        fontSize: "18px",
      }}
      href={href}
    >
      {children}
    </a>
  )
}

export function CookingFullscreen({
  recipeName,
  recipeId,
  recipeSource,
  ingredients,
  sections,
  steps,
  notes,
  checkedIngredients,
}: {
  readonly recipeId: number
  readonly recipeName: string
  readonly recipeSource: string | null
  readonly ingredients: readonly Ingredient[]
  readonly sections: readonly {
    readonly id: number
    readonly title: string
    readonly position: string
  }[]
  readonly steps: readonly Step[]
  readonly notes: readonly Note[]
  readonly checkedIngredients: Readonly<Record<number, boolean>>
}) {
  const channel = useTeamChannel("cookChecklist")
  const user = useUser()
  const avatarUrl = user.avatarURL
  usePresence<{
    avatarUrl: string

    active?: boolean
  }>(channel, { avatarUrl, active: true })
  return (
    <div {...stylex.props(styles.root)}>
      <div
        {...stylex.props(styles.container)}
        // oxlint-disable-next-line local/no-restricted-syntax
        style={{
          overflow: "auto",
          height: "100%",
        }}
      >
        <div {...stylex.props(styles.cookingFullscreenColumn)}>
          <div>
            <Button to={recipeURL(recipeId, recipeName)}>
              ← Return to Recipe
            </Button>
          </div>

          <div
            id="ingredients"
            {...stylex.props(styles.cookingFullscreenContainer)}
            // oxlint-disable-next-line local/no-restricted-syntax
            style={{
              fontSize: "2rem",
              lineHeight: "1em",
              fontFamily: "Georgia,serif",
            }}
          >
            {recipeName}
          </div>

          <div {...stylex.props(styles.grid)}>
            <Ingredients
              ingredients={ingredients}
              sections={sections}
              recipeId={recipeId}
              checkedIngredients={checkedIngredients}
            />

            <Steps steps={steps} />
            <div />
            <Notes notes={notes} recipeId={recipeId} />
          </div>
          {notEmpty(recipeSource) && (
            // oxlint-disable-next-line local/no-restricted-syntax
            <div style={{ fontSize: "14px", display: "flex", gap: "0.25rem" }}>
              <div>from</div>
              <RecipeSource source={recipeSource} />
            </div>
          )}
          <div {...stylex.props(styles.row)}>
            <div {...stylex.props(styles.cookingFullscreenRow)}>
              <TabAnchor href="#ingredients">ingredients</TabAnchor>
              <TabAnchor href="#steps">steps</TabAnchor>
              <TabAnchor href="#notes">notes</TabAnchor>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
