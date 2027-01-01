import * as stylex from "@stylexjs/stylex"
import {
  HitAttributeHighlightResult,
  HitHighlightResult,
} from "instantsearch.js"
import { memo } from "react"
import { Link } from "react-router-dom"

import { CustomHighlight } from "@/components/CustomHighlight"
import { Image } from "@/components/Image"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"
import { useSearchRecipes } from "@/queries/useSearchRecipes"
import { breakpoints } from "@/tokens.stylex"
import { recipeURL } from "@/urls"

const styles = stylex.create({
  root: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  link: {
    display: "flex",
    flexDirection: "column",
  },
  container: {
    maxHeight: { default: "128px", [breakpoints.sm]: "180px" },
    minHeight: { default: "128px", [breakpoints.sm]: "180px" },
  },
  column: {
    display: "flex",
    height: "100%",
    flexDirection: "column",
    gap: "0.25rem",
    paddingBottom: "0.5rem",
    paddingTop: "0.25rem",
    lineHeight: "1.25rem",
  },
  archivedat: {
    textDecorationLine: "line-through",
  },
  recipeListItemContainer: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 2,
    textOverflow: "ellipsis",
  },
  author: {
    display: "block",
    fontSize: "0.875rem",
    lineHeight: "1.25rem",
  },
})

function HighlightIngredients({ hit }: { hit: Hit }) {
  // `ingredients` isn't retrieved (to keep the payload small), so it's only
  // present in the highlight results.
  const ingredientHighlights =
    // oxlint-disable-next-line typescript/consistent-type-assertions
    ((hit._highlightResult as { ingredients?: unknown } | undefined)
      ?.ingredients ?? []) as HitHighlightResult[]
  if ((ingredientHighlights.length ?? 0) === 0) {
    return null
  }
  return (
    <div {...stylex.props(styles.root)}>
      {ingredientHighlights.map((x, index) => {
        // oxlint-disable-next-line typescript/consistent-type-assertions
        const name = x?.name as HitAttributeHighlightResult | null
        if (!name || name.matchLevel === "none") {
          return null
        }

        return (
          <CustomHighlight
            key={index}
            attribute={`ingredients.${index}.name`}
            hit={hit}
          />
        )
      })}
    </div>
  )
}

type Hit = NonNullable<ResponseFromUse<typeof useSearchRecipes>>["hits"][number]

// Memoized so re-renders of the list (e.g. toggling filters) skip unchanged cards.
export const RecipeListItem = memo(function RecipeListItem({
  index,
  hit,
}: {
  readonly index: number
  readonly url?: string
  readonly hit: Hit
}) {
  const url = recipeURL(hit.id, hit.name)

  return (
    <Link tabIndex={0} to={url} {...stylex.props(styles.link)}>
      <div {...stylex.props(styles.container)}>
        <Image
          // lazy load everything after the first 20ish
          lazyLoad={index > 20}
          size="large"
          sources={
            hit.primary_image && {
              url: hit.primary_image.url,
              backgroundUrl: hit.primary_image.background_url,
            }
          }
          // TODO: add back background image with backdrop-filter: blur /
          // filter: blur when it isn't super slow in safari or when we add
          // windowing / virtualized lists or maybe an intersection observer?
          // rel: https://discourse.webflow.com/t/my-site-is-extremely-slow-in-safari-practically-unusable/167272/9
          // rel: https://graffino.com/til/CjT2jrcLHP-how-to-fix-filter-blur-performance-issue-in-safari
          // rel: https://stackoverflow.com/questions/31713468/css-blur-filter-performance
          blur="none"
          grayscale={hit.archived_at != null}
        />
      </div>
      <div {...stylex.props(styles.column)}>
        <div
          {...stylex.props(
            hit.archived_at != null && styles.archivedat,
            styles.recipeListItemContainer,
          )}
        >
          <CustomHighlight attribute="name" hit={hit} />
        </div>
        {hit.author && (
          <div {...stylex.props(styles.author)}>
            <CustomHighlight attribute="author" hit={hit} />
          </div>
        )}
        <HighlightIngredients hit={hit} />
      </div>
    </Link>
  )
})
