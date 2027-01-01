import * as stylex from "@stylexjs/stylex"

import { Button } from "@/components/Buttons"
import { RecipeListItem } from "@/pages/recipe-list/RecipeItem"
import { pathRecipeAdd } from "@/paths"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"
import { useSearchRecipes } from "@/queries/useSearchRecipes"
import { breakpoints } from "@/tokens.stylex"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  root: {
    marginInline: "auto",
    marginTop: "0.5rem",
    display: "flex",
    flexDirection: "column",
    alignItems: "center",
    gap: "0.25rem",
  },
  noMatchingRecipeRoot: {
    gridColumnStart: 1,
    gridColumnEnd: -1,
    justifySelf: "center",
    wordBreak: "break-word",
  },
  grid: {
    display: "grid",
    gap: "0.5rem",
    gridTemplateColumns: {
      default: "repeat(auto-fill,minmax(175px,1fr))",
      [breakpoints.sm]: "repeat(auto-fill,minmax(225px,1fr))",
    },
  },
  matchesRoot: {
    display: "flex",
    flexWrap: "wrap",
    columnGap: "0.5rem",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
  },
})

function Results({
  recipes,
  query,
}: {
  readonly recipes: JSX.Element[]
  readonly query: string
}) {
  if (recipes.length === 0 && query !== "") {
    return <NoMatchingRecipe query={query} />
  }
  return <>{recipes}</>
}

function AddRecipeCallToAction() {
  return (
    <div {...stylex.props(styles.root)}>
      <div>No recipes here.</div>
      <Button variant="primary" size="small" to={pathRecipeAdd({})}>
        Add a Recipe
      </Button>
    </div>
  )
}

function NoMatchingRecipe({ query }: { readonly query: string }) {
  return (
    <div {...stylex.props(styles.noMatchingRecipeRoot)}>
      No recipes found matching <strong>{query}</strong>
    </div>
  )
}

type Hits = NonNullable<ResponseFromUse<typeof useSearchRecipes>>["hits"]

export function RecipeList(props: {
  readonly xstyle?: XStyle
  readonly advancedSearch?: boolean
  readonly hits: Hits
  readonly isSuccess: boolean
  readonly query: string
}) {
  const recipeItems = props.hits.map((hit, index) => {
    return <RecipeListItem key={hit.id} index={index} hit={hit} />
  })

  if (!props.query && recipeItems.length === 0 && props.isSuccess) {
    return <AddRecipeCallToAction />
  }

  return (
    <div {...stylex.props(props.xstyle)}>
      <div {...stylex.props(styles.grid)}>
        <Results recipes={recipeItems} query={props.query ?? ""} />
      </div>
    </div>
  )
}

export function Matches({
  nbHits,
  archivedCount,
  showArchived,
}: {
  nbHits: number
  archivedCount: number
  showArchived: boolean
}) {
  return (
    <div {...stylex.props(styles.matchesRoot)}>
      <span>matches: {nbHits}</span>{" "}
      <span>{showArchived && <>(archived: {archivedCount})</>}</span>
    </div>
  )
}
