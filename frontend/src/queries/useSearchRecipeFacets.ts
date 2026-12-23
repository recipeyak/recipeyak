import { keepPreviousData, useQuery } from "@tanstack/react-query"

import { useAlgoliaContext } from "@/components/algoliaContext"
import { useIsTeamKnown, useTeamId } from "@/useTeamId"

export function useSearchRecipeFacets({
  facetName,
  facetQuery,
  indexName = "recipes",
}: {
  facetName: string
  facetQuery: string
  indexName?: "recipes" | "ingredients"
}) {
  const searchClient = useAlgoliaContext()

  const teamId = useTeamId()
  const isTeamKnown = useIsTeamKnown()

  return useQuery({
    enabled: isTeamKnown,
    placeholderData: keepPreviousData,
    queryKey: [teamId, "search-facets", indexName, facetName, facetQuery],
    queryFn: () =>
      searchClient.searchForFacetValues([
        { indexName, params: { facetName, facetQuery } },
      ]),
  })
}
