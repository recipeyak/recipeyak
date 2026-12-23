import { useIsLoggedIn } from "@/auth"
import { RequireUser } from "@/components/RequireUser"
import { LandingPage } from "@/pages/index/LandingPage"
import { UserHome } from "@/pages/index/UserHome"

export const HomePage = () => {
  const loggedIn = useIsLoggedIn()
  if (loggedIn) {
    return (
      <RequireUser>
        <UserHome />
      </RequireUser>
    )
  }
  return <LandingPage />
}
