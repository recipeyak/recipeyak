import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen, waitFor } from "@testing-library/react"
import * as Ably from "ably"
import { AblyProvider } from "ably/react"
import { HttpResponse } from "msw"
import { HelmetProvider } from "react-helmet-async"
import { MemoryRouter, Route } from "react-router-dom"

import { HomePage } from "@/pages/index/Index.page"
import { RecipeDetailPage } from "@/pages/recipe-detail/RecipeDetail.page"
import { pathHome, pathRecipeDetail } from "@/paths"
import { setItem } from "@/storage"
import { http as rest, server } from "@/testUtils"

const CHANNEL = "team:2:calendar:74:scheduled_recipe"

// Render a page with the user request held until `respond` is called, recording
// the requests made and the Ably channels attached.
function renderPage(path: string) {
  setItem("loggedIn", "1")
  // jsdom doesn't implement matchMedia
  vi.stubGlobal("matchMedia", () => ({
    matches: false,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
  }))
  const requests: string[] = []
  let respond = () => {}
  const held = new Promise<void>((resolve) => {
    respond = resolve
  })
  server.use(
    rest.get("http://localhost:3000/api/v1/user/", async () => {
      await held
      return HttpResponse.json({
        id: 123,
        name: "",
        email: "foo@example.com",
        avatar_url: "",
        schedule_team: 2,
        calendar_id: 74,
        theme_day: "light",
        theme_night: "dark",
        theme_mode: "single",
      })
    }),
    rest.all("http://localhost:3000/api/v1/*", ({ request }) => {
      requests.push(new URL(request.url).pathname)
      return HttpResponse.json({}, { status: 404 })
    }),
  )
  const ably = new Ably.Realtime({ key: "a.b:c", autoConnect: false })
  const attached = new Set<string>()
  const getChannel = ably.channels.get.bind(ably.channels)
  vi.spyOn(ably.channels, "get").mockImplementation((name, options) => {
    const channel = getChannel(name, options)
    channel.attach = () => {
      attached.add(name)
      return Promise.resolve(null)
    }
    return channel
  })

  render(
    <AblyProvider client={ably}>
      <QueryClientProvider
        client={
          new QueryClient({ defaultOptions: { queries: { retry: false } } })
        }
      >
        <MemoryRouter initialEntries={[path]}>
          <HelmetProvider>
            <Route exact path={pathHome.pattern} component={HomePage} />
            <Route
              path={pathRecipeDetail.pattern}
              component={RecipeDetailPage}
            />
          </HelmetProvider>
        </MemoryRouter>
      </QueryClientProvider>
    </AblyProvider>,
  )
  return { respond, attached, requests }
}

test("home page renders before the user loads without attaching to ably", async () => {
  const { respond, attached } = renderPage("/")

  expect(screen.getByText("Schedule")).toBeInTheDocument()
  expect([...attached]).toEqual([])

  // let the held requests finish so the mock server can shut down
  respond()
  await waitFor(() => {
    expect(attached.size).toBe(1)
  })
})

test("home page attaches to the team's channel once the user loads", async () => {
  const { respond, attached } = renderPage("/")

  respond()

  await waitFor(() => {
    expect([...attached]).toEqual([CHANNEL])
  })
  expect(screen.getAllByText("Schedule")).not.toHaveLength(0)
})

test("home page holds team requests until the user loads", async () => {
  const { respond, requests } = renderPage("/")

  await new Promise((resolve) => setTimeout(resolve, 50))
  expect(requests).toEqual([])

  respond()
  await waitFor(() => {
    expect([...requests].sort()).toEqual([
      "/api/v1/calendar/",
      "/api/v1/recipes/recently_created",
      "/api/v1/recipes/recently_viewed",
      "/api/v1/t/2/",
    ])
  })
})

test("recipe page fetches the recipe once", async () => {
  const { respond, requests } = renderPage("/recipes/123")

  await new Promise((resolve) => setTimeout(resolve, 50))
  respond()

  // requests for the loaded team have gone out and settled
  await waitFor(() => {
    expect(requests).toContain("/api/v1/t/2/")
    expect(screen.getByText("recipe not found")).toBeInTheDocument()
  })
  expect(requests.filter((x) => x === "/api/v1/recipes/123/")).toHaveLength(1)
  expect(requests).not.toContain("/api/v1/t/-1/")
})
