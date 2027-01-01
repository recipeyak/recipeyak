import { Link } from "react-router-dom"

import { clx } from "@/classnames"
import { Image } from "@/components/Image"
import { recipeURL } from "@/urls"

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
  className,
}: {
  recipe: Recipe
  to?: string
  imageSize?: 40 | 48
  className?: string
}) {
  return (
    <Link to={to} className={className}>
      <div className="flex items-center gap-2">
        <Image
          width={imageSize}
          height={imageSize}
          size="small"
          grayscale={!!r.archivedAt}
          sources={r.primaryImage}
          rounded
        />
        <div className="flex w-full flex-col">
          <div
            className={clx(
              "line-clamp-1 text-ellipsis",
              r.archivedAt != null && "line-through",
            )}
          >
            {r.name}
          </div>
          <div className="line-clamp-1 text-ellipsis text-[0.875em]">
            {r.author}
          </div>
        </div>
      </div>
    </Link>
  )
}
