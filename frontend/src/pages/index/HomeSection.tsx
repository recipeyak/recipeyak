import React from "react"

export function SectionTitle({ children }: { children: React.ReactNode }) {
  return <div className="pb-1 text-base font-medium">{children}</div>
}

export function SectionContainer({ children }: { children: React.ReactNode }) {
  return (
    <div
      className="w-full rounded-md border border-solid border-[--color-border] bg-[--color-background-calendar-day] p-3 text-sm sm:w-[350px] sm:max-w-[350px]"
      children={children}
    />
  )
}
