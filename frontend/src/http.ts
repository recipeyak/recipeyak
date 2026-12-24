import * as Sentry from "@sentry/react"
import axios, { AxiosError } from "axios"

import { logout } from "@/auth"
import { queryClient } from "@/components/queryClient"
import { uuid4 } from "@/uuid"

// Cloudflare limits how often each IP can use the auth endpoints. It blocks
// for 10 seconds, with a response that isn't one of our API's errors.
export const TOO_MANY_ATTEMPTS =
  "Too many attempts. Try again in a few seconds."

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
  const maintenanceMode = error.response && error.response.status === 503
  // Report all 500 errors
  const serverError =
    !maintenanceMode && error.response && error.response.status >= 500
  // Report request timeouts
  const requestTimeout = error.code === "ECONNABORTED"
  const unAuthenticated =
    // eslint-disable-next-line @typescript-eslint/no-unsafe-member-access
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

  // eslint-disable-next-line @typescript-eslint/no-unsafe-argument
  (error) => handleResponseError(error),
)

baseHttp.interceptors.request.use(
  (cfg) => {
    // eslint-disable-next-line @typescript-eslint/no-unsafe-member-access
    cfg.headers["X-Request-ID"] = uuid4()

    return cfg
  },

  (error) => Promise.reject(error),
)
