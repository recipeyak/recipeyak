import { Link } from "react-router-dom"

import { BetterLabel } from "@/components/Label"
import { pathPassword } from "@/paths"

export function ChangePassword({ hasPassword }: { hasPassword: boolean }) {
  return (
    <div className="flex flex-col gap-1">
      <BetterLabel>Password</BetterLabel>
      <Link
        to={pathPassword({})}
        className="self-start rounded-md border border-solid border-[--color-border] bg-[--color-background-card] px-2 py-1 text-xs font-medium"
      >
        {hasPassword ? "Change password" : "Set password"}
      </Link>
    </div>
  )
}
