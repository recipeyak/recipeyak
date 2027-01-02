import * as stylex from "@stylexjs/stylex"
import { Link } from "react-router-dom"

import { Image } from "@/components/Image"
import { fontSizes } from "@/tokens.stylex"
import { recipeURL } from "@/urls"

const styles = stylex.create({
  slide: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  details: {
    display: "flex",
    width: "100%",
    flexDirection: "column",
  },
  name: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
  },
  archivedAt: {
    textDecorationLine: "line-through",
  },
  author: {
    overflow: "hidden",
    display: "-webkit-box",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: 1,
    textOverflow: "ellipsis",
    fontSize: fontSizes.xs,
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
  xstyle?: stylex.StyleXStyles
}) {
  return (
    <Link to={to} {...stylex.props(xstyle)}>
      <div {...stylex.props(styles.slide)}>
        <Image
          width={imageSize}
          height={imageSize}
          size="small"
          grayscale={!!r.archivedAt}
          sources={r.primaryImage}
          rounded
        />
        <div {...stylex.props(styles.details)}>
          <div
            {...stylex.props(
              styles.name,
              r.archivedAt != null && styles.archivedAt,
            )}
          >
            {r.name}
          </div>
          <div {...stylex.props(styles.author)}>{r.author}</div>
        </div>
      </div>
    </Link>
  )
}
