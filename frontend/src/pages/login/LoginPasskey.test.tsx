import {
  browserSupportsWebAuthnAutofill,
  startAuthentication,
} from "@simplewebauthn/browser"
import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { HttpResponse } from "msw"
import { HelmetProvider } from "react-helmet-async"
import { MemoryRouter, Route } from "react-router-dom"
import { beforeEach, vi } from "vitest"

import { LoginPage } from "@/pages/login/Login.page"
import { http as rest, server } from "@/testUtils"

vi.mock("@simplewebauthn/browser", () => ({
  browserSupportsWebAuthn: () => true,
  browserSupportsWebAuthnAutofill: vi.fn(),
  startAuthentication: vi.fn(),
  WebAuthnAbortService: { cancelCeremony: vi.fn() },
}))
vi.mock("@/components/ably", () => ({
  client: { auth: { authorize: () => Promise.resolve() } },
}))

const ASSERTION = {
  id: "credential-id",
  rawId: "credential-id",
  type: "public-key" as const,
  clientExtensionResults: {},
  response: { authenticatorData: "", clientDataJSON: "", signature: "" },
}

const USER = {
  avatar_url: "",
  email: "foo@example.com",
  name: "",
  id: 123,
  schedule_team: null,
  calendar_id: null,
  has_password: false,
  theme_day: "light",
  theme_night: "dark",
  theme_mode: "single",
}

const START_URL = "http://localhost:3000/api/v1/auth/passkey/login/start"
const LOGIN_URL = "http://localhost:3000/api/v1/auth/passkey/login"

function renderLogin() {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <MemoryRouter
        initialEntries={[{ pathname: "/login", state: { from: "/recipes" } }]}
      >
        <HelmetProvider>
          <Route path="/login" component={LoginPage} />
          <Route path="/recipes">logged in</Route>
        </HelmetProvider>
      </MemoryRouter>
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  vi.mocked(browserSupportsWebAuthnAutofill).mockResolvedValue(false)
  vi.mocked(startAuthentication).mockReset()
  server.use(
    rest.post(START_URL, () =>
      HttpResponse.json({ ceremony_id: "ceremony", options: {} }),
    ),
    rest.post(LOGIN_URL, async ({ request }) => {
      expect(await request.json()).toEqual({
        ceremony_id: "ceremony",
        credential: ASSERTION,
      })
      return HttpResponse.json({ user: USER })
    }),
  )
})

test("logs in with the passkey button", async () => {
  vi.mocked(startAuthentication).mockResolvedValue(ASSERTION)
  renderLogin()

  await userEvent.click(screen.getByText("Sign In with Passkey"))

  expect(await screen.findByText("logged in")).toBeInTheDocument()
})

test("logs in with an autofilled passkey", async () => {
  vi.mocked(browserSupportsWebAuthnAutofill).mockResolvedValue(true)
  vi.mocked(startAuthentication).mockResolvedValue(ASSERTION)
  renderLogin()

  expect(await screen.findByText("logged in")).toBeInTheDocument()
  expect(startAuthentication).toHaveBeenCalledWith(
    expect.objectContaining({ useBrowserAutofill: true }),
  )
})

test("shows why a passkey was rejected", async () => {
  vi.mocked(startAuthentication).mockResolvedValue(ASSERTION)
  server.use(
    rest.post(LOGIN_URL, () =>
      HttpResponse.json(
        { error: { code: "invalid_passkey", message: "bad passkey" } },
        { status: 400 },
      ),
    ),
  )
  renderLogin()

  await userEvent.click(screen.getByText("Sign In with Passkey"))

  expect(await screen.findByText("bad passkey")).toBeInTheDocument()
})

test("shows no error when the prompt is dismissed", async () => {
  const dismissed = new Error("dismissed")
  dismissed.name = "NotAllowedError"
  vi.mocked(startAuthentication).mockRejectedValue(dismissed)
  renderLogin()
  const button = screen.getByText("Sign In with Passkey")

  await userEvent.click(button)

  await waitFor(() => {
    expect(startAuthentication).toHaveBeenCalled()
    expect(button).toBeEnabled()
  })
  expect(screen.queryByText(/something went wrong/i)).not.toBeInTheDocument()
})
