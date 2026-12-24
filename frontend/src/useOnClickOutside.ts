import { RefObject, useEffect, useEffectEvent } from "react"

export function useOnClickOutside(
  ref: RefObject<HTMLElement | null>,
  handler: (target: Node) => void,
) {
  const onPress = useEffectEvent((event: MouseEvent | TouchEvent) => {
    if (
      ref.current &&
      event.target instanceof Node &&
      !ref.current.contains(event.target)
    ) {
      handler(event.target)
    }
  })

  useEffect(() => {
    const listener = (event: MouseEvent | TouchEvent) => {
      onPress(event)
    }
    document.addEventListener("mousedown", listener)
    document.addEventListener("touchstart", listener, { passive: true })
    return () => {
      document.removeEventListener("mousedown", listener)
      document.removeEventListener("touchstart", listener)
    }
  }, [])
}
