import * as stylex from "@stylexjs/stylex"
import { UseQueryResult } from "@tanstack/react-query"
import { addWeeks, parseISO, startOfToday } from "date-fns"
import format from "date-fns/format"
import isAfter from "date-fns/isAfter"
import isBefore from "date-fns/isBefore"
import isValid from "date-fns/isValid"
import { groupBy } from "lodash-es"
import React, { useEffect, useRef, useState } from "react"
import { useHistory } from "react-router"
import { Link } from "react-router-dom"

import { Button } from "@/components/Buttons"
import { DateInput } from "@/components/DateInput"
import { toISODateString } from "@/date"
import {
  IGetShoppingListResponse,
  IIngredientItem,
  IQuantity,
  useShoppingListFetch,
} from "@/queries/useShoppingListFetch"
import { removeQueryParams, setQueryParams } from "@/querystring"
import { ingredientByNameAlphabetical } from "@/sorters"
import { normalizeUnitsFracs } from "@/text"
import { toast } from "@/toast"
import { breakpoints, colors } from "@/tokens.stylex"
import { recipeURL } from "@/urls"

const styles = stylex.create({
  root: {
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
  },
  shoppingListListRoot: {
    maxHeight: "425px",
    minHeight: "74px",
    overflowY: "auto",
    borderRadius: { default: 0, [breakpoints.sm]: "0.375rem" },
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    padding: "0.75rem",
    color: colors.text,
  },
  pending: {
    opacity: 0.7,
  },
  text: {
    textAlign: "center",
  },
  container: {
    cursor: "auto",
    userSelect: "text",
  },
  recipeAccordianRoot: {
    display: "flex",
    flexDirection: "column",
    justifyContent: "space-between",
  },
  row: {
    display: "flex",
    width: "100%",
    alignItems: "center",
    justifyContent: "space-between",
  },
  recipeAccordianText: {
    fontWeight: 500,
  },
  column: {
    display: "flex",
    flexDirection: "column",
  },
  link: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
  },
  shoppingListRoot: {
    display: "flex",
    width: "100%",
    flexDirection: "column",
    gap: "0.25rem",
  },
  shoppingListRow: {
    display: "flex",
    width: "100%",
    alignItems: "center",
    gap: "0.5rem",
  },
  title: {
    fontSize: "1rem",
    lineHeight: "1.5rem",
  },
})

const selectElementText = (el: Element) => {
  const sel = window.getSelection()
  if (sel == null) {
    return
  }
  const range = document.createRange()
  range.selectNodeContents(el)
  sel.removeAllRanges()
  sel.addRange(range)
}

const removeSelection = () => {
  const sel = window.getSelection()
  if (sel == null) {
    return
  }
  sel.removeAllRanges()
}

function formatMonth(date: number | Date | null) {
  if (date == null) {
    return ""
  }
  return format(date, "yyyy-MM-dd")
}

function toQuantity(x: IQuantity): string {
  if (x.unit === "NONE") {
    return x.quantity
  }
  if (x.unit === "SOME") {
    return "some"
  }
  if (x.unit === "UNKNOWN" && x.unknown_unit == null) {
    return x.quantity
  }
  if (x.unit === "UNKNOWN" && x.unknown_unit != null) {
    return x.quantity + " " + x.unknown_unit
  }
  const unit = x.unit.toLowerCase()
  return x.quantity + " " + unit
}

function quantitiesToString(quantities: ReadonlyArray<IQuantity>): string {
  return quantities.map(toQuantity).join(" + ")
}

function ShoppingListItem({
  item: [name, { quantities }],
}: {
  item: [string, IIngredientItem]
}) {
  const units = normalizeUnitsFracs(quantitiesToString(quantities))

  return (
    // oxlint-disable-next-line react/forbid-elements
    <section key={name + units} {...stylex.props(styles.root)}>
      {units} {name}
    </section>
  )
}

interface IShoppingListContainerProps {
  readonly items: UseQueryResult<IGetShoppingListResponse, unknown>
}

const ShoppingListList = React.forwardRef<
  HTMLDivElement | null,
  IShoppingListContainerProps
>((props, ref) => {
  if (props.items.isError) {
    return <div>error fetching shoppinglist</div>
  }

  const items =
    props.items.isSuccess || props.items.isRefetchError
      ? Object.entries(props.items.data.ingredients)
      : []

  const groups = Object.entries(groupBy(items, (x) => x[1]?.category))

  return (
    <div
      {...stylex.props(
        styles.shoppingListListRoot,
        props.items.isPending || props.items.isRefetching
          ? styles.pending
          : null,
      )}
    >
      {props.items.isPending ? (
        <div
          {...stylex.props(styles.text)}
          data-testid="shopping list items loading"
        >
          loading...
        </div>
      ) : (
        <div
          ref={ref}
          {...stylex.props(styles.container)}
          data-testid="shopping-list-items"
        >
          {groups.map(([groupName, values], groupIndex) => {
            values.sort((x, y) => ingredientByNameAlphabetical(x[0], y[0]))
            return (
              <div key={groupName}>
                {groupIndex > 0 && (
                  // ensure copying the list has a new line between categories

                  // oxlint-disable-next-line react/forbid-elements, local/no-restricted-syntax
                  <section style={{ maxHeight: "0.5rem" }}>
                    <br />
                  </section>
                )}
                {values.map(([name, quantities]) => {
                  if (quantities == null) {
                    return null
                  }
                  return (
                    <ShoppingListItem key={name} item={[name, quantities]} />
                  )
                })}
              </div>
            )
          })}
        </div>
      )}
    </div>
  )
})

function RecipeAccordian({
  recipes,
}: {
  // null when loading
  recipes:
    | {
        scheduledRecipeId: number
        recipeId: number
        recipeName: string
      }[]
    | null
}) {
  const [show, setShow] = useState(false)
  return (
    <div {...stylex.props(styles.recipeAccordianRoot)}>
      <div {...stylex.props(styles.row)}>
        <div {...stylex.props(styles.recipeAccordianText)}>
          {recipes?.length ?? "-"}{" "}
          {recipes?.length === 1 ? "recipe" : "recipes"}
        </div>
        <Button
          size="small"
          onClick={() => {
            setShow(!show)
          }}
        >
          {show ? "Hide" : "Show"}
        </Button>
      </div>
      {show && (
        <div {...stylex.props(styles.column)}>
          {recipes?.map((r) => {
            return (
              <Link
                key={r.scheduledRecipeId}
                to={recipeURL(r.recipeId, r.recipeName)}
                {...stylex.props(styles.link)}
              >
                {r.recipeName}
              </Link>
            )
          })}
        </div>
      )}
    </div>
  )
}

function ShoppingList() {
  const ref = useRef<HTMLDivElement>(null)
  const [startDay, setStartDay] = useState(startOfToday())
  const [endDay, setEndDay] = useState(addWeeks(startOfToday(), 1))

  const shoppingList = useShoppingListFetch({ startDay, endDay })
  const history = useHistory()

  useEffect(() => {
    setQueryParams(history, {
      shoppingStartDay: toISODateString(startDay),
      shoppingEndDay: toISODateString(endDay),
    })
    return () => {
      removeQueryParams(history, ["shoppingStartDay", "shoppingEndDay"])
    }
  }, [history, startDay, endDay])

  const handleSetStartDay = (e: React.ChangeEvent<HTMLInputElement>) => {
    const date = parseISO(e.target.value)
    if (!isValid(date)) {
      return
    }
    setStartDay(date)
    if (isAfter(date, endDay)) {
      setEndDay(date)
    }
  }

  const handleSetEndDay = (e: React.ChangeEvent<HTMLInputElement>) => {
    const date = parseISO(e.target.value)
    if (!isValid(date)) {
      return
    }
    setEndDay(date)
    if (isBefore(date, startDay)) {
      setStartDay(date)
    }
  }

  const handleCopyToClipboard = () => {
    const el = ref.current
    if (el == null) {
      return
    }
    selectElementText(el)
    document.execCommand("copy")
    removeSelection()
    toast("Shopping list copied to clipboard!")
  }

  const recipes = shoppingList.data?.recipes ?? null

  return (
    <div {...stylex.props(styles.shoppingListRoot)}>
      <div {...stylex.props(styles.shoppingListRoot)}>
        <div {...stylex.props(styles.shoppingListRow)}>
          <DateInput
            onChange={handleSetStartDay}
            placeholder="from"
            value={formatMonth(startDay)}
          />
          <h2 {...stylex.props(styles.title)}>→</h2>
          <DateInput
            onChange={handleSetEndDay}
            placeholder="to"
            value={formatMonth(endDay)}
          />
        </div>
        <RecipeAccordian recipes={recipes} />
        <Button size="small" onClick={handleCopyToClipboard}>
          Copy to Clipboard
        </Button>
      </div>
      <ShoppingListList items={shoppingList} ref={ref} />
    </div>
  )
}

export default ShoppingList
