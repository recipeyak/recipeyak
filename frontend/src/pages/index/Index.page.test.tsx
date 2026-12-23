import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen, waitFor } from "@testing-library/react"
import * as Ably from "ably"
import { AblyProvider } from "ably/react"
import { delay, HttpResponse } from "msw"
import { HelmetProvider } from "react-helmet-async"
import { MemoryRouter } from "react-router-dom"

import { HomePage } from "@/pages/index/Index.page"
import { setItem } from "@/storage"
import { http as rest, server } from "@/testUtils"

test("home page only uses the loaded user's ably channel", async () => {
  setItem("loggedIn", "1")
  // jsdom doesn't implement matchMedia
  vi.stubGlobal("matchMedia", () => ({
    matches: false,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
  }))
  server.use(
    rest.get("http://localhost:3000/api/v1/user/", async () => {
      await delay(50)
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
    rest.get("http://localhost:3000/api/v1/*", () =>
      HttpResponse.json({}, { status: 404 }),
    ),
  )
  const ably = new Ably.Realtime({ key: "a.b:c", autoConnect: false })
  const getChannel = vi.spyOn(ably.channels, "get")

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

  await waitFor(() => {
    expect(screen.getByText("Schedule")).toBeInTheDocument()
  })
  expect(new Set(getChannel.mock.calls.map(([name]) => name))).toEqual(
    new Set(["team:2:calendar:74:scheduled_recipe"]),
  )
})
