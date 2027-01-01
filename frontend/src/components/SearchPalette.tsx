import * as stylex from "@stylexjs/stylex"
import { clamp } from "lodash-es"
import { useRef } from "react"
import { useFocusVisible } from "react-aria"
import { Link, useHistory } from "react-router-dom"

import { isMobile } from "@/browser"
import { CustomHighlight } from "@/components/CustomHighlight"
import { Image } from "@/components/Image"
import { Palette } from "@/components/Palette"
import { pathRecipesList } from "@/paths"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"
import { useRecentlyViewedRecipesList } from "@/queries/useRecentlyViewedRecipesList"
import { useSearchRecipes } from "@/queries/useSearchRecipes"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"
import { recipeURL } from "@/urls"
import { useOnClickOutside } from "@/useOnClickOutside"

const styles = stylex.create({
  suggestion: {
    overflowX: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    paddingInline: "0.25rem",
    paddingBlock: "0.125rem",
  },
  currentSelection: {
    borderRadius: "0.375rem",
    backgroundColor: colors.borderSelectedDay,
  },
  result: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  resultDetails: {
    display: "flex",
    flexDirection: "column",
    overflowX: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "pre",
  },
  resultName: {
    flexGrow: 0,
    overflowX: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "pre",
  },
  archivedat: {
    textDecorationLine: "line-through",
  },
  resultAuthor: {
    flexGrow: 1,
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
  },
  footer: {
    display: "flex",
    justifyContent: "space-between",
    borderTopWidth: "1px",
    borderRightWidth: 0,
    borderBottomWidth: 0,
    borderLeftWidth: 0,
    borderStyle: "solid",
    borderColor: colors.border,
    paddingBlock: "0.25rem",
  },
  resultCount: {
    color: colors.textMuted,
  },
})

type Hits = NonNullable<ResponseFromUse<typeof useSearchRecipes>>["hits"]

export function SearchIcon({
  xstyle,
  size = 16,
}: {
  xstyle?: stylex.StyleXStyles
  size?: number
}) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      {...stylex.props(xstyle)}
    >
      <circle cx="11" cy="11" r="8" />
      <path d="m21 21-4.3-4.3" />
    </svg>
  )
}

function useSearchResults(query: string) {
  const results = useSearchRecipes({ query, limit: 6 })
  const recentlyViewedRecipes = useRecentlyViewedRecipesList()
  const recentlyViewedRecipeHits: Hits =
    recentlyViewedRecipes.data?.map((x) => ({
      archived_at: x.archivedAt,
      author: x.author,
      id: x.id,
      name: x.name,
      objectID: x.id.toString(),
      primary_image: x.primaryImage
        ? {
            background_url: x.primaryImage.backgroundUrl,
            url: x.primaryImage.url,
          }
        : null,
    })) ?? []

  const hitCount = !query
    ? recentlyViewedRecipeHits.length
    : (results.data?.result.nbHits ?? 0)

  // Show recently viewed recipes when there's no search query.
  const hits = !query ? recentlyViewedRecipeHits : (results.data?.hits ?? [])

  return [hits, hitCount] as const
}

export function SearchPalette({
  query,
  setQuery,
  selectedIndex,
  onClose,
  setSelectedIndex,
  triggerRef,
}: {
  query: string
  setQuery: (_: string) => void
  selectedIndex: number
  onClose: () => void
  setSelectedIndex: (_: (_: number) => number) => void
  triggerRef: React.RefObject<HTMLButtonElement | null>
}) {
  const [hits, hitCount] = useSearchResults(query)

  // Used to avoid showing focus ring on mobile (devices without keyboards)
  const { isFocusVisible } = useFocusVisible({
    autoFocus: true,
  })
  const paletteRef = useRef<HTMLDivElement>(null)
  useOnClickOutside(paletteRef, (target) => {
    // Avoid immediately closing search palette on open.
    if (!triggerRef.current?.contains(target)) {
      onClose()
    }
  })

  const history = useHistory()
  const handleSearchKeydown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    // We need to extract the key from the synthetic event before we lose the
    // event.
    switch (e.key) {
      case "Escape": {
        // end up with the trigger button focused when a user hits
        // escape so they can press enter to open the modal again
        onClose()
        break
      }
      case "ArrowUp":
        // prevent arrow key from moving cursor to start of input
        e.preventDefault()
        setSelectedIndex((s) => clamp(s - 1, 0, hits.length - 1))
        break
      case "ArrowDown":
        // prevent arrow key from moving cursor to end of input
        e.preventDefault()
        setSelectedIndex((s) => clamp(s + 1, 0, hits.length - 1))
        break
      case "Enter": {
        const suggestion = hits?.[selectedIndex]
        if (suggestion) {
          history.push(recipeURL(suggestion.id, suggestion.name))
        }
        onClose()
        break
      }
    }
  }

  const suggestions = hits.map((hit, index) => {
    const isCurrentSelection = index === selectedIndex && isFocusVisible
    return (
      <Link
        key={hit.id}
        to={recipeURL(hit.id, hit.name)}
        {...stylex.props(
          styles.suggestion,
          isCurrentSelection && !isMobile() && styles.currentSelection,
        )}
        onClick={() => {
          onClose()
        }}
        onDragStart={(e) => {
          e.dataTransfer.setData("recipeyak/recipe", JSON.stringify(hit))
          e.dataTransfer.effectAllowed = "copyMove"
        }}
      >
        <div {...stylex.props(styles.result)}>
          <Image
            width={40}
            height={40}
            size="small"
            grayscale={hit.archived_at != null}
            sources={
              hit.primary_image && {
                url: hit.primary_image.url,
                backgroundUrl: hit.primary_image.background_url,
              }
            }
            rounded
          />
          <div {...stylex.props(styles.resultDetails)}>
            <div
              {...stylex.props(
                styles.resultName,
                hit.archived_at != null && styles.archivedat,
              )}
            >
              <CustomHighlight hit={hit} attribute="name" />{" "}
            </div>
            {hit.author && (
              <div {...stylex.props(styles.resultAuthor)}>
                <CustomHighlight hit={hit} attribute="author" />
              </div>
            )}
          </div>
        </div>
      </Link>
    )
  })
  return (
    <Palette
      ref={paletteRef}
      icon={<SearchIcon />}
      value={query}
      onChange={(e) => {
        setQuery(e.target.value)
      }}
      onKeyDown={handleSearchKeydown}
      suggestions={suggestions}
      footer={
        <div {...stylex.props(styles.footer, styles.suggestion)}>
          <span {...stylex.props(styles.resultCount)}>results: {hitCount}</span>
          <Link
            to={{
              pathname: pathRecipesList({}),
              search: `search=${encodeURIComponent(query ?? "")}`,
            }}
            data-testid="search browse"
          >
            Browse
          </Link>
        </div>
      }
    />
  )
}
