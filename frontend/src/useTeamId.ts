import { useUserFetch } from "@/queries/useUserFetch"

export function useTeamId(): number {
  const res = useUserFetch()
  // TODO: put this in the preload so we can avoid this
  return res.data?.schedule_team ?? -1
}

/**
 * Whether we're done finding out the user's team.
 *
 * Pass as `enabled` to queries keyed by `useTeamId()`. Otherwise they fetch once
 * under the -1 placeholder and again when the user loads.
 */
export function useIsTeamKnown(): boolean {
  return !useUserFetch().isPending
}
