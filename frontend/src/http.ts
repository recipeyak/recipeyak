import * as Sentry from "@sentry/react"
import axios, { AxiosError } from "axios"

import { logout } from "@/auth"
import { queryClient } from "@/components/queryClient"
import { uuid4 } from "@/uuid"

// Cloudflare limits how often each IP can use the auth endpoints. It blocks
// for 10 seconds, with a response that isn't one of our API's errors.
export const TOO_MANY_ATTEMPTS =
  "Too many attempts. Try again in a few seconds."

function errorResponse(error: unknown): object | undefined {
  if (typeof error !== "object" || error === null || !("response" in error)) {
    return undefined
  }
  const response: unknown = error.response
  if (typeof response !== "object" || response === null) {
    return undefined
  }
  return response
}

export function errorStatus(error: unknown): number | undefined {
  const response = errorResponse(error)
  if (
    response !== undefined &&
    "status" in response &&
    typeof response.status === "number"
  ) {
    return response.status
  }
  return undefined
}

export function errorMessage(error: unknown): string | undefined {
  const response = errorResponse(error)
  if (response === undefined || !("data" in response)) {
    return undefined
  }
  const data: unknown = response.data
  if (typeof data !== "object" || data === null) {
    return undefined
  }
  if (
    "message" in data &&
    typeof data.message === "string" &&
    data.message.length > 0
  ) {
    return data.message
  }
  if (
    "error" in data &&
    typeof data.error === "object" &&
    data.error !== null &&
    "message" in data.error &&
    typeof data.error.message === "string" &&
    data.error.message.length > 0
  ) {
    return data.error.message
  }
  if (
    "detail" in data &&
    typeof data.detail === "string" &&
    data.detail.length > 0
  ) {
    return data.detail
  }
  return undefined
}

export const baseHttp = axios.create()

// Don't report the error's or response's other properties. They include the
// request body, which has the user's password when they log in or sign up.
function captureHttpError(error: AxiosError, level: "error" | "info") {
  Sentry.captureException(error, {
    level,
    tags: { responseStatus: error.response?.status, code: error.code },
    extra: {
      method: error.config.method,
      url: error.config.url,
      response: error.response?.data,
    },
  })
}

const handleResponseError = (error: AxiosError) => {
  // 503 means we are in maintenance mode. Reload to show maintenance page.
  const maintenanceMode = error.response?.status === 503
  // Report all 500 errors
  const serverError =
    !maintenanceMode && error.response && error.response.status >= 500
  // Report request timeouts
  const requestTimeout = error.code === "ECONNABORTED"
  const unAuthenticated =
    // oxlint-disable-next-line typescript/no-unsafe-member-access
    error.response?.data?.error?.code === "not_authenticated"
  if (maintenanceMode) {
    location.reload()
  } else if (serverError || requestTimeout) {
    captureHttpError(error, "error")
  } else if (unAuthenticated) {
    logout(queryClient)
  } else {
    // NOTE(chdsbd): I think it's a good idea just to report any other bad
    // status to Sentry.
    captureHttpError(error, "info")
  }

  return Promise.reject(error)
}

baseHttp.interceptors.response.use(
  (response) => response,

  // oxlint-disable-next-line typescript/no-unsafe-argument
  (error) => handleResponseError(error),
)

baseHttp.interceptors.request.use(
  (cfg) => {
    // oxlint-disable-next-line typescript/no-unsafe-member-access
    cfg.headers["X-Request-ID"] = uuid4()

    return cfg
  },

  (error) => Promise.reject(error),
)
