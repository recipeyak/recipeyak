import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen, waitFor } from "@testing-library/react"
import * as Ably from "ably"
import { AblyProvider } from "ably/react"
import { HttpResponse } from "msw"
import { HelmetProvider } from "react-helmet-async"
import { MemoryRouter } from "react-router-dom"

import { HomePage } from "@/pages/index/Index.page"
import { setItem } from "@/storage"
import { http as rest, server } from "@/testUtils"

const CHANNEL = "team:2:calendar:74:scheduled_recipe"

// Render the home page with the user and calendar requests held until
// `respond` is called, recording the Ably channels that get attached.
function renderHomePage() {
  setItem("loggedIn", "1")
  // jsdom doesn't implement matchMedia
  vi.stubGlobal("matchMedia", () => ({
    matches: false,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
  }))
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
    rest.get("http://localhost:3000/api/v1/calendar/", async () => {
      await held
      return HttpResponse.json({
        scheduledRecipes: [],
        settings: { syncEnabled: false, calendarLink: "" },
      })
    }),
    rest.get("http://localhost:3000/api/v1/*", () =>
      HttpResponse.json({}, { status: 404 }),
    ),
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
        <MemoryRouter>
          <HelmetProvider>
            <HomePage />
          </HelmetProvider>
        </MemoryRouter>
      </QueryClientProvider>
    </AblyProvider>,
  )
  return { respond, attached }
}

test("home page renders before the user loads without attaching to ably", async () => {
  const { respond, attached } = renderHomePage()

  expect(screen.getByText("Schedule")).toBeInTheDocument()
  expect([...attached]).toEqual([])

  // let the held requests finish so the mock server can shut down
  respond()
  await waitFor(() => {
    expect(attached.size).toBe(1)
  })
})

test("home page attaches to the team's channel once the user loads", async () => {
  const { respond, attached } = renderHomePage()

  respond()

  await waitFor(() => {
    expect([...attached]).toEqual([CHANNEL])
  })
  expect(screen.getAllByText("Schedule")).not.toHaveLength(0)
})
