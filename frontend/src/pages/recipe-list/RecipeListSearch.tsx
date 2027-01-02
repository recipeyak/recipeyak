import * as stylex from "@stylexjs/stylex"
import { snakeCase } from "lodash-es"
import { useDeferredValue, useEffect, useRef, useState } from "react"
import { useHistory, useLocation } from "react-router"

import { Button } from "@/components/Buttons"
import { Matches, RecipeList } from "@/components/RecipeSearchList"
import { SearchInput } from "@/components/SearchInput"
import { useSearchRecipeFacets } from "@/queries/useSearchRecipeFacets"
import { useSearchRecipes } from "@/queries/useSearchRecipes"
import { useUserById } from "@/queries/useUserById"
import { removeQueryParams, setQueryParams } from "@/querystring"
import { breakpoints } from "@/tokens.stylex"
import { useUser } from "@/useUser"

const styles = stylex.create({
  root: {
    display: "flex",
    width: { default: "100%", [breakpoints.sm]: "fit-content" },
    flexDirection: "column",
    maxHeight: { default: null, [breakpoints.sm]: "12rem" },
    minHeight: { default: null, [breakpoints.sm]: "12rem" },
  },
  filterLabel: {
    fontWeight: 500,
  },
  filterOption: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  label: {
    overflowX: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
  },
  search: {
    marginInline: "auto",
    display: "flex",
    maxWidth: "1000px",
    flexDirection: "column",
    gap: "0.5rem",
    paddingTop: { default: "0.5rem", [breakpoints.sm]: 0 },
  },
  summary: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  summaryRow: {
    display: "flex",
    width: "100%",
    alignItems: "center",
    justifyContent: "space-between",
  },
  toolsRow: {
    display: "flex",
    gap: "0.5rem",
  },
  button: {
    display: "flex",
    height: "100%",
    alignItems: "center",
    gap: "0.5rem",
    paddingInline: "0.5rem",
  },
  toolsPanel: {
    display: "flex",
    width: { default: "100%", [breakpoints.sm]: "fit-content" },
    flexWrap: "wrap",
    columnGap: "1.5rem",
  },
  searchBy: {
    display: "flex",
    flexDirection: "column",
  },
  recipeList: {
    width: "100%",
  },
})

function CustomRefinement({
  indexName,
  attribute,
  label,
  onChange,
  facetFilters,
}: {
  indexName: "recipes" | "ingredients"
  attribute: "tags"
  label: string
  onChange: (_: { tags: string[] }) => void
  facetFilters: { tags: string[] }
}) {
  const [facetQuery, setFacetQuery] = useState("")
  const facetResults = useSearchRecipeFacets({
    indexName,
    facetName: attribute,
    facetQuery,
  })

  const items = facetResults.data?.[0].facetHits ?? []

  return (
    <div {...stylex.props(styles.root)}>
      <div {...stylex.props(styles.filterLabel)}>{label}</div>
      <SearchInput
        placeholder="search..."
        onChange={(e) => {
          setFacetQuery(e.target.value)
        }}
      />
      <div>
        {items.map((item) => {
          const itemIsRefined = facetFilters[attribute].includes(item.value)
          return (
            <div key={item.value} {...stylex.props(styles.filterOption)}>
              {/* oxlint-disable-next-line react/forbid-elements */}
              <input
                type="checkbox"
                id={label + item.value}
                checked={itemIsRefined}
                onChange={(e) => {
                  if (!e.target.checked) {
                    onChange({
                      [attribute]: facetFilters[attribute].filter(
                        (x) => x !== item.value,
                      ),
                    })
                  } else {
                    onChange({
                      [attribute]: facetFilters[attribute].concat(item.value),
                    })
                  }
                }}
              />
              <label
                htmlFor={label + item.value}
                {...stylex.props(styles.label)}
              >
                {item.value}
              </label>
            </div>
          )
        })}
      </div>
    </div>
  )
}

function UserToggleFilter({
  userId,
  prefixLabel,
  onClick,
}: {
  onClick: () => void
  userId: string
  prefixLabel: string
}) {
  const user = useUserById({
    id: userId,
  })
  if (user.data == null) {
    return null
  }
  return (
    <div {...stylex.props(styles.filterOption)}>
      {/* oxlint-disable-next-line react/forbid-elements */}
      <input
        id={`user_toggle_filter_${snakeCase(prefixLabel)}`}
        type="checkbox"
        defaultChecked={true}
        onChange={onClick}
      />
      <label htmlFor={`user_toggle_filter_${snakeCase(prefixLabel)}`}>
        {prefixLabel} {user.data.name}
      </label>
    </div>
  )
}

const userToggleFilters = [
  { key: "AndCreatedById", label: "Created by" },
  { key: "AndArchivedById", label: "Archived by" },
  { key: "AndScheduledById", label: "Scheduled by" },
  { key: "AndPrimaryImageCreatedById", label: "Primary image created by" },
] as const

function RecipesToggle({
  onChange,
  facetFilters,
}: {
  facetFilters: FacetFilters
  onChange: (_: Partial<FacetFilters>) => void
}) {
  return (
    <div>
      <div {...stylex.props(styles.filterLabel)}>Recipes</div>
      <div {...stylex.props(styles.filterOption)}>
        {/* oxlint-disable-next-line react/forbid-elements */}
        <input
          id="archived_recipes"
          type="checkbox"
          checked={facetFilters.OrArchived}
          onChange={(event) => {
            const isRefined = event.target.checked
            if (isRefined) {
              onChange({ OrArchived: true })
            } else {
              onChange({ OrArchived: false })
            }
          }}
        />
        <label htmlFor="archived_recipes">Archived recipes</label>
      </div>
      <div {...stylex.props(styles.filterOption)}>
        {/* oxlint-disable-next-line react/forbid-elements */}
        <input
          id="never_scheduled"
          type="checkbox"
          checked={facetFilters.AndNeverScheduled}
          onChange={(event) => {
            const isRefined = event.target.checked
            if (isRefined) {
              onChange({ AndNeverScheduled: true })
            } else {
              onChange({ AndNeverScheduled: false })
            }
          }}
        />
        <label htmlFor="never_scheduled">Never scheduled recipes</label>
      </div>

      {userToggleFilters.map((filter) => {
        const id = facetFilters[filter.key]
        if (id == null) {
          return null
        }
        return (
          <UserToggleFilter
            key={filter.key}
            userId={id}
            prefixLabel={filter.label}
            onClick={() => {
              onChange({ [filter.key]: null })
            }}
          />
        )
      })}
    </div>
  )
}
type SearchFieldOptions = "name_author" | "ingredient_name"

type FacetFilters = {
  OrArchived: boolean
  AndNeverScheduled: boolean
  tags: string[]
  AndCreatedById: string | null
  AndArchivedById: string | null
  AndScheduledById: string | null
  AndFavoriteByUserId: string | null
  AndPrimaryImageCreatedById: string | null
}

function serializeFacetFilters(
  facetFilters: FacetFilters,
): Array<string | Array<string>> {
  let filters: Array<string | Array<string>> = []
  for (const [key, value] of Object.entries(facetFilters)) {
    if (key === "OrArchived" && value === false) {
      filters.push("archived:false")
    } else if (key === "AndNeverScheduled" && value === true) {
      filters.push("scheduled_count_all_time:0")
    } else if (key === "tags" && Array.isArray(value) && value.length > 0) {
      const tags: string[] = []
      for (const tag of value) {
        tags.push(`tags:${tag}`)
      }
      filters.push(tags)
    } else if (key === "AndCreatedById" && value != null) {
      filters.push(`created_by_id:${value}`)
    } else if (key === "AndArchivedById" && value != null) {
      filters.push(`archived_by_id:${value}`)
    } else if (key === "AndScheduledById" && value != null) {
      filters.push(`scheduled_by_id:${value}`)
    } else if (key === "AndFavoriteByUserId" && value != null) {
      filters.push(`favorite_by_user_id:${value}`)
    } else if (key === "AndPrimaryImageCreatedById" && value != null) {
      filters.push(`primary_image.created_by_id:${value}`)
    }
  }
  return filters
}

function useThrottle(value: string, interval: number = 500) {
  const [throttledValue, setThrottledValue] = useState(value)
  const lastUpdated = useRef<number | null>(null)

  useEffect(() => {
    const now = Date.now()

    if (lastUpdated.current && now >= lastUpdated.current + interval) {
      lastUpdated.current = now
      setThrottledValue(value)
    } else {
      const id = window.setTimeout(() => {
        lastUpdated.current = now
        setThrottledValue(value)
      }, interval)

      return () => {
        window.clearTimeout(id)
      }
    }
  }, [value, interval])

  return throttledValue
}

function useUpdateQueryParams(query: string) {
  const throttledQuery = useThrottle(query)
  const history = useHistory()

  useEffect(() => {
    if (throttledQuery === "") {
      removeQueryParams(history, ["search"])
    } else {
      setQueryParams(history, { search: throttledQuery })
    }
  }, [history, throttledQuery])
}

function useSearchTools() {
  const history = useHistory()
  const [showAdvanced, setAdvanced] = useState<boolean>(() => {
    const params = new URLSearchParams(window.location.search)
    return params.get("search_tools") === "1"
  })

  function toggle() {
    setAdvanced((s) => {
      if (s) {
        removeQueryParams(history, ["search_tools"])
        return false
      }
      setQueryParams(history, { search_tools: "1" })
      return true
    })
  }

  return {
    enabled: showAdvanced,
    toggle,
  } as const
}

function useSearchByState() {
  const location = useLocation()
  const history = useHistory()
  const [searchBy, setSearchByState] = useState<SearchFieldOptions>(() => {
    const params = new URLSearchParams(location.search)
    const searchByParam = params.get("search_by")
    if (
      searchByParam === "name_author" ||
      searchByParam === "ingredient_name"
    ) {
      return searchByParam
    }
    return "name_author"
  })

  function setSearchBy(x: SearchFieldOptions) {
    setQueryParams(history, {
      search_by: x,
    })
    setSearchByState(x)
  }
  return [searchBy, setSearchBy] as const
}

function useFacetFiltersState() {
  const location = useLocation()
  const history = useHistory()
  const [facetFilters, setFacetFilterState] = useState<FacetFilters>(() => {
    const params = new URLSearchParams(location.search)

    return {
      OrArchived: params.get("or_archived") === "1",
      AndNeverScheduled: params.get("and_never_scheduled") === "1",
      tags: params.getAll("tag"),
      AndCreatedById: params.get("created_by_id"),
      AndArchivedById: params.get("archived_by_id"),
      AndScheduledById: params.get("scheduled_by_id"),
      AndFavoriteByUserId: params.get("favorite_by_user_id"),
      AndPrimaryImageCreatedById: params.get("primary_image_created_by_id"),
    }
  })

  function setFacetFilters(x: Partial<FacetFilters>) {
    if ("AndNeverScheduled" in x) {
      setQueryParams(history, {
        and_never_scheduled: x.AndNeverScheduled ? "1" : undefined,
      })
    }
    if ("OrArchived" in x) {
      setQueryParams(history, { or_archived: x.OrArchived ? "1" : undefined })
    }
    if ("tags" in x) {
      setQueryParams(history, { tag: x.tags ?? [] })
    }
    if ("AndCreatedById" in x) {
      setQueryParams(history, {
        created_by_id: x.AndCreatedById ?? undefined,
      })
    }
    if ("AndArchivedById" in x) {
      setQueryParams(history, {
        archived_by_id: x.AndArchivedById ?? undefined,
      })
    }
    if ("AndScheduledById" in x) {
      setQueryParams(history, {
        scheduled_by_id: x.AndScheduledById ?? undefined,
      })
    }
    if ("AndPrimaryImageCreatedById" in x) {
      setQueryParams(history, {
        primary_image_created_by_id: x.AndPrimaryImageCreatedById ?? undefined,
      })
    }
    if ("AndFavoriteByUserId" in x) {
      setQueryParams(history, {
        favorite_by_user_id: x.AndFavoriteByUserId ?? undefined,
      })
    }
    setFacetFilterState((s) => ({ ...s, ...x }))
  }
  return [facetFilters, setFacetFilters] as const
}

function useSearchState() {
  const location = useLocation()
  const [query, setQuery] = useState(() => {
    const query = new URLSearchParams(location.search).get("search")
    return query ?? ""
  })
  return [query, setQuery] as const
}

const emptyHits: never[] = []

export function RecipeSearchList() {
  const searchTools = useSearchTools()
  const [searchBy, setSearchBy] = useSearchByState()
  const user = useUser()
  const [query, setQuery] = useSearchState()
  const [facetFilters, setFacetFilters] = useFacetFiltersState()

  useUpdateQueryParams(query)

  const indexName = searchBy === "name_author" ? "recipes" : "ingredients"

  const serializedFacetFilters = facetFilters
    ? serializeFacetFilters(facetFilters)
    : []

  const results = useSearchRecipes({
    query,
    indexName,
    facetFilters: serializedFacetFilters,
    limit: 1000,
  })

  const totalCount = results.data?.result.nbHits ?? 0
  // Render the result grid at low priority so typing in the search box stays
  // responsive.
  const hits = useDeferredValue(results.data?.hits ?? emptyHits)
  const showArchived = facetFilters.OrArchived === false
  const archivedCount =
    results.data?.archivedFacetData.facets?.["archived"]?.["true"] ?? 0

  return (
    <div {...stylex.props(styles.search)}>
      <SearchInput
        value={query}
        onChange={(e) => {
          setQuery(e.target.value)
        }}
        placeholder={
          searchBy === "name_author"
            ? "Search by title & author..."
            : "Search by ingredient..."
        }
      />
      <div {...stylex.props(styles.summary)}>
        <div {...stylex.props(styles.summaryRow)}>
          <Matches
            nbHits={totalCount}
            archivedCount={archivedCount}
            showArchived={showArchived}
          />

          <div {...stylex.props(styles.toolsRow)}>
            <Button
              xstyle={styles.button}
              size="small"
              onClick={() => {
                const userId = user.id?.toString() ?? null
                if (facetFilters.AndFavoriteByUserId) {
                  setFacetFilters({ AndFavoriteByUserId: null })
                } else {
                  setFacetFilters({ AndFavoriteByUserId: userId })
                }
              }}
            >
              {/* oxlint-disable-next-line react/forbid-elements */}
              <input
                type="checkbox"
                checked={!!facetFilters.AndFavoriteByUserId}
              />
              <span>Favorites</span>
            </Button>
            <Button size="small" onClick={searchTools.toggle}>
              {searchTools.enabled ? "Hide Search Tools" : "Search Tools"}
            </Button>
          </div>
        </div>

        {searchTools.enabled && (
          <div {...stylex.props(styles.toolsPanel)}>
            <div {...stylex.props(styles.searchBy)}>
              <label {...stylex.props(styles.filterLabel)}>Search by</label>
              <div {...stylex.props(styles.filterOption)}>
                {/* oxlint-disable-next-line react/forbid-elements */}
                <input
                  type="radio"
                  id="name_author"
                  name="search_by"
                  defaultChecked={searchBy === "name_author"}
                  onChange={() => {
                    setSearchBy("name_author")
                  }}
                />
                <label htmlFor="name_author">name & author</label>
              </div>
              <div {...stylex.props(styles.filterOption)}>
                {/* oxlint-disable-next-line react/forbid-elements */}
                <input
                  type="radio"
                  name="search_by"
                  id="ingredient_name"
                  defaultChecked={searchBy === "ingredient_name"}
                  onChange={() => {
                    setSearchBy("ingredient_name")
                  }}
                />
                <label htmlFor="ingredient_name">ingredient name</label>
              </div>
            </div>
            <CustomRefinement
              indexName={indexName}
              facetFilters={facetFilters}
              label="Tags"
              attribute="tags"
              onChange={setFacetFilters}
            />
            <RecipesToggle
              facetFilters={facetFilters}
              onChange={setFacetFilters}
            />
          </div>
        )}

        <RecipeList
          hits={hits}
          xstyle={styles.recipeList}
          advancedSearch={searchTools.enabled}
          query={query}
          isSuccess={results.isSuccess}
        />
      </div>
    </div>
  )
}
