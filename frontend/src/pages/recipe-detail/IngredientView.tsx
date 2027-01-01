import * as stylex from "@stylexjs/stylex"
import { GripVertical } from "lucide-react"
import { DragElementWrapper, DragSourceOptions } from "react-dnd"

import { bakingStyles } from "@/components/bakingStyles"
import { Markdown } from "@/components/Markdown"
import { RecipeFetchResponse as Recipe } from "@/queries/useRecipeFetch"
import { normalizeUnitsFracs } from "@/text"
import { breakpoints, colors } from "@/tokens.stylex"

const styles = stylex.create({
  markdown: {
    fontWeight: 500,
  },
  optional: {
    color: { default: colors.textMuted, [breakpoints.print]: "black" },
  },
  root: {
    display: "flex",
    cursor: "auto",
    userSelect: "text",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "0.25rem",
    whiteSpace: "pre-wrap",
    paddingBottom: "0.5rem",
    lineHeight: "1.25rem",
  },
  gripVertical: {
    flexShrink: 0,
    cursor: "move",
  },
})

type Ingredient = Recipe["ingredients"][number]
interface IIngredientVIewProps {
  readonly quantity: Ingredient["quantity"]
  readonly name: Ingredient["name"]
  readonly description: Ingredient["description"]
  readonly optional: Ingredient["optional"]
  readonly dragRef: DragElementWrapper<DragSourceOptions> | undefined
}

export function IngredientViewContent({
  quantity,
  name,
  description,
  optional,
}: Omit<IIngredientVIewProps, "dragRef">) {
  description = description
    ? ", " + normalizeUnitsFracs(description).trim()
    : ""
  name = normalizeUnitsFracs(name.trim())
  quantity = normalizeUnitsFracs(quantity).trim()
  const isBakingSoda = name.toLocaleLowerCase() === "baking soda"
  const isBakingPowder = name.toLocaleLowerCase() === "baking powder"
  return (
    <>
      <Markdown inline xstyle={styles.markdown}>
        {quantity}
      </Markdown>{" "}
      <Markdown
        inline
        xstyle={[
          isBakingSoda && bakingStyles.soda,
          isBakingPowder && bakingStyles.powder,
        ]}
      >
        {name}
      </Markdown>
      <Markdown inline>{description}</Markdown>{" "}
      {optional ? (
        <span {...stylex.props(styles.optional)}>[optional]</span>
      ) : (
        ""
      )}
    </>
  )
}

export default function IngredientView({
  quantity,
  name,
  description,
  optional,
  dragRef,
  isEditing,
}: IIngredientVIewProps & { isEditing: boolean }) {
  return (
    <div
      {...stylex.props(styles.root)}
      ref={(el) => {
        dragRef?.(el)
      }}
    >
      {isEditing && (
        <GripVertical size={18} {...stylex.props(styles.gripVertical)} />
      )}
      <span>
        <IngredientViewContent
          quantity={quantity}
          description={description}
          name={name}
          optional={optional}
        />
      </span>
    </div>
  )
}
