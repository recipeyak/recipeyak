import { KeyRound } from "lucide-react"

import { Button } from "@/components/Buttons"

export function PasskeyButton({
  children,
  loading,
  disabled,
  onClick,
}: {
  children: string
  loading: boolean
  disabled?: boolean
  onClick: () => void
}) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2 text-sm text-[--color-text-muted]">
        <div className="h-px grow bg-[--color-border]" />
        or
        <div className="h-px grow bg-[--color-border]" />
      </div>
      <Button
        className="flex w-full items-center justify-center gap-2"
        loading={loading}
        disabled={disabled}
        onClick={onClick}
      >
        <KeyRound size={16} />
        {children}
      </Button>
    </div>
  )
}
