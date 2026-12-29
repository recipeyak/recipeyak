import { History } from "history"

import { queryClient } from "@/components/queryClient"
import { GIT_SHA } from "@/settings"

const RELOADED_FOR_RELEASE_KEY = "recipeyak-reloaded-for-release"

let deployedRelease: string = GIT_SHA

export function setDeployedRelease(release: unknown) {
  if (typeof release === "string") {
    deployedRelease = release
  }
}

export function reloadOnNavigationWhenStale(history: History) {
  let pathname = history.location.pathname
  return history.listen((location, action) => {
    const isNewPage = location.pathname !== pathname
    pathname = location.pathname
    if (
      action !== "PUSH" ||
      !isNewPage ||
      deployedRelease === GIT_SHA ||
      queryClient.isMutating() > 0 ||
      sessionStorage.getItem(RELOADED_FOR_RELEASE_KEY) === deployedRelease
    ) {
      return
    }
    sessionStorage.setItem(RELOADED_FOR_RELEASE_KEY, deployedRelease)
    window.location.reload()
  })
}
