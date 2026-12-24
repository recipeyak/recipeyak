import { useCallback, useRef, useState } from "react"

/**
 * State whose newest value can be read before React re-renders, e.g. when one
 * event both reorders a list and saves the result.
 */
export function useLatestState<T>(initial: () => T) {
  const [state, setState] = useState(initial)
  const latest = useRef(state)
  const update = useCallback((updater: (prev: T) => T) => {
    latest.current = updater(latest.current)
    setState(latest.current)
  }, [])
  const getLatest = useCallback(() => latest.current, [])
  return [state, update, getLatest] as const
}
