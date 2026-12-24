export type Spring = {
  value: number
  velocity: number
  target: number | null
}

const SPRING_FREQUENCY = (2 * Math.PI) / 0.35
const RUBBER_BAND = 0.55
const PAGE_DECELERATION = 0.998
const DISMISS_DECELERATION = 0.995
const DISMISS_FRACTION = 0.15
const VELOCITY_WINDOW_MS = 100

export function createSpring(value: number): Spring {
  return { value, velocity: 0, target: null }
}

export function stepSpring(
  spring: Spring,
  seconds: number,
  restDelta: number,
): void {
  if (spring.target == null) {
    return
  }
  const offset = spring.value - spring.target
  const slope = spring.velocity + SPRING_FREQUENCY * offset
  const decay = Math.exp(-SPRING_FREQUENCY * seconds)
  const nextOffset = (offset + slope * seconds) * decay
  spring.velocity =
    (spring.velocity - SPRING_FREQUENCY * slope * seconds) * decay
  spring.value = spring.target + nextOffset
  if (
    Math.abs(nextOffset) < restDelta &&
    Math.abs(spring.velocity) < restDelta * SPRING_FREQUENCY
  ) {
    spring.value = spring.target
    spring.velocity = 0
    spring.target = null
  }
}

export function releaseSpring(
  spring: Spring,
  target: number,
  velocity: number,
): void {
  const maxVelocity = SPRING_FREQUENCY * Math.abs(target - spring.value)
  spring.velocity = Math.max(-maxVelocity, Math.min(maxVelocity, velocity))
  spring.target = target
}

export function holdSpring(spring: Spring): void {
  spring.velocity = 0
  spring.target = null
}

function project(velocityPerSecond: number, deceleration: number): number {
  return ((velocityPerSecond / 1000) * deceleration) / (1 - deceleration)
}

export function rubberBand(page: number, lastPage: number): number {
  const bound = Math.max(0, Math.min(lastPage, page))
  const overshoot = page - bound
  return (
    bound + (overshoot * RUBBER_BAND) / (1 + RUBBER_BAND * Math.abs(overshoot))
  )
}

export function undoRubberBand(page: number, lastPage: number): number {
  const bound = Math.max(0, Math.min(lastPage, page))
  const overshoot = page - bound
  return bound + overshoot / (RUBBER_BAND * (1 - Math.abs(overshoot)))
}

export function getTargetPage({
  startPage,
  page,
  velocity,
  index,
  lastPage,
}: {
  startPage: number
  page: number
  velocity: number
  index: number
  lastPage: number
}): number {
  const moved = page - startPage
  const isContinuing = moved * (index - startPage) > 0
  const from = isContinuing ? index + moved : page
  const base = Math.floor(from)
  const projected = Math.round(from + project(velocity, PAGE_DECELERATION))
  const target = Math.max(base, Math.min(base + 1, projected))
  return Math.max(0, index - 1, Math.min(lastPage, index + 1, target))
}

export function shouldDismiss({
  distance,
  velocity,
  height,
}: {
  distance: number
  velocity: number
  height: number
}): boolean {
  const projected = distance + project(velocity, DISMISS_DECELERATION)
  return (
    Math.sign(projected) === Math.sign(distance) &&
    Math.abs(projected) > height * DISMISS_FRACTION
  )
}

export type Sample = { x: number; y: number; time: number }

export function getVelocity(
  samples: readonly Sample[],
  now: number,
): { x: number; y: number } {
  const recent = samples.filter((s) => now - s.time <= VELOCITY_WINDOW_MS)
  const first = recent.at(0)
  const last = recent.at(-1)
  if (first == null || last == null || last.time <= first.time) {
    return { x: 0, y: 0 }
  }
  const seconds = (last.time - first.time) / 1000
  return { x: (last.x - first.x) / seconds, y: (last.y - first.y) / seconds }
}
