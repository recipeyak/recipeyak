import * as Sentry from "@sentry/react"
import { useMutation, useQueryClient } from "@tanstack/react-query"
import { useHistory } from "react-router"

import { teamDelete } from "@/api/teamDelete"
import { errorMessage, errorStatus } from "@/http"
import { pathHome } from "@/paths"
import { toast } from "@/toast"

export function useTeamDelete() {
  const history = useHistory()
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ teamId }: { teamId: number }) =>
      teamDelete({ team_id: teamId }),
    onSuccess: (_res, vars) => {
      history.push(pathHome({}))
      toast.success(`Team deleted`)
      queryClient.removeQueries({
        queryKey: ["teams", vars.teamId],
      })
    },
    onError: (err) => {
      let message = "Uh Oh! Something went wrong."
      const status = errorStatus(err)

      if (status === 403) {
        message =
          errorMessage(err) ?? "You are not authorized to delete this team"
      } else if (status === 404) {
        message =
          errorMessage(err) ??
          "The team you are attempting to delete doesn't exist"
      } else {
        Sentry.captureException(err)
      }
      toast.error(message)
    },
  })
}
