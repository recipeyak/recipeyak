import * as stylex from "@stylexjs/stylex"
import { Link } from "react-router-dom"

import { Image } from "@/components/Image"
import { recipeURL } from "@/urls"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  row: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  column: {
    display: "flex",
    width: "100%",
    flexDirection: "column",
  },
  container: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
  },
  archivedAt: {
    textDecorationLine: "line-through",
  },
  recipeSlideContainer: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
    fontSize: "0.875em",
  },
})

export type Recipe = {
  readonly id: number | string
  readonly name: string
  readonly author: string | null
  readonly archivedAt: string | null
  readonly primaryImage: {
    id: number | string
    url: string
    backgroundUrl: string | null
  } | null
}

export function RecipeSlide({
  recipe: r,
  to = recipeURL(r.id, r.name),
  imageSize = 48,
  xstyle,
}: {
  recipe: Recipe
  to?: string
  imageSize?: 40 | 48
  xstyle?: XStyle
}) {
  return (
    <Link to={to} {...stylex.props(xstyle)}>
      <div {...stylex.props(styles.row)}>
        <Image
          width={imageSize}
          height={imageSize}
          size="small"
          grayscale={!!r.archivedAt}
          sources={r.primaryImage}
          rounded
        />
        <div {...stylex.props(styles.column)}>
          <div
            {...stylex.props(
              styles.container,
              r.archivedAt != null && styles.archivedAt,
            )}
          >
            {r.name}
          </div>
          <div {...stylex.props(styles.recipeSlideContainer)}>{r.author}</div>
        </div>
      </div>
    </Link>
  )
}
