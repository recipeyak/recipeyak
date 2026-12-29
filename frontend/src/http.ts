import * as Sentry from "@sentry/react"
import axios, { AxiosError } from "axios"

import { API_VERSION } from "@/api/apiVersion"
import { logout } from "@/auth"
import { queryClient } from "@/components/queryClient"
import { setDeployedRelease } from "@/release"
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

const RELOADED_FOR_UPDATE_KEY = "recipeyak-reloaded-for-update"

function reloadForUpdate(error: AxiosError) {
  const version = String(API_VERSION)
  if (sessionStorage.getItem(RELOADED_FOR_UPDATE_KEY) === version) {
    captureHttpError(error, "error")
    return
  }
  sessionStorage.setItem(RELOADED_FOR_UPDATE_KEY, version)
  location.reload()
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
  const outdated =
    // oxlint-disable-next-line typescript/no-unsafe-member-access
    error.response?.data?.error?.code === "client_outdated"
  if (outdated) {
    reloadForUpdate(error)
  } else if (maintenanceMode) {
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
  (response) => {
    // oxlint-disable-next-line typescript/no-unsafe-member-access
    setDeployedRelease(response.headers["x-release"])
    return response
  },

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
