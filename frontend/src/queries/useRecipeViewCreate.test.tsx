import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { renderHook, waitFor } from "@testing-library/react"

import { recipeRecentlyViewed } from "@/api/recipeRecentlyViewed"
import { recipeViewCreate } from "@/api/recipeViewCreate"
import { useRecipeViewCreate } from "@/queries/useRecipeViewCreate"

vi.mock("@/useTeamId", () => ({
  useTeamId: () => 2,
  useIsTeamKnown: () => true,
}))
vi.mock("@/api/recipeViewCreate")
vi.mock("@/api/recipeRecentlyViewed")

test("viewing a recipe refreshes the recently viewed cache", async () => {
  const recipes = [
    { id: 5, name: "Soup", author: null, archivedAt: null, primaryImage: null },
  ]
  vi.mocked(recipeViewCreate).mockResolvedValue(undefined)
  vi.mocked(recipeRecentlyViewed).mockResolvedValue(recipes)
  const client = new QueryClient()

  renderHook(
    () => {
      useRecipeViewCreate({ recipeId: 5 })
    },
    {
      wrapper: ({ children }) => (
        <QueryClientProvider client={client}>{children}</QueryClientProvider>
      ),
    },
  )

  await waitFor(() => {
    expect(client.getQueryData([2, "recently-viewed-recipes"])).toEqual(recipes)
  })
})
