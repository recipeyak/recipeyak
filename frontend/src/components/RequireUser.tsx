import { Loader } from "@/components/Loader"
import { useUserFetch } from "@/queries/useUserFetch"

/**
 * Wait for the user before rendering pages that depend on their team.
 *
 * `useTeamId()` falls back to -1 while the user loads, which would have pages
 * subscribe to Ably channels the user can't access. It also crashes when a
 * child sees the loaded user before the parent rendering its ChannelProvider.
 */
export function RequireUser({ children }: { children: React.ReactNode }) {
  const user = useUserFetch()
  if (user.isPending) {
    return <Loader />
  }
  return <>{children}</>
}
