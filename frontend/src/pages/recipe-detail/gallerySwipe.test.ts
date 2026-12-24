import {
  createSpring,
  getTargetPage,
  getVelocity,
  releaseSpring,
  rubberBand,
  shouldDismiss,
  stepSpring,
  undoRubberBand,
} from "@/pages/recipe-detail/gallerySwipe"

describe("getTargetPage", () => {
  it("returns to the current photo after a short, slow drag", () => {
    expect(
      getTargetPage({
        startPage: 1,
        page: 1.3,
        velocity: 0,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(1)
  })

  it("moves on after dragging past halfway", () => {
    expect(
      getTargetPage({
        startPage: 1,
        page: 1.6,
        velocity: 0,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(2)
  })

  it("moves on after a short flick", () => {
    expect(
      getTargetPage({
        startPage: 1,
        page: 1.1,
        velocity: 5,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(2)
    expect(
      getTargetPage({
        startPage: 1,
        page: 0.9,
        velocity: -5,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(0)
  })

  it("stays when the finger flicks back before release", () => {
    expect(
      getTargetPage({
        startPage: 1,
        page: 1.6,
        velocity: -5,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(1)
  })

  it("moves at most one photo", () => {
    expect(
      getTargetPage({
        startPage: 1,
        page: 1.2,
        velocity: 100,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(2)
  })

  it("moves on again when flicked before the last swipe has settled", () => {
    expect(
      getTargetPage({
        startPage: 0.3,
        page: 0.6,
        velocity: 3,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(2)
    expect(
      getTargetPage({
        startPage: 0.4,
        page: 0.6,
        velocity: 3,
        index: 2,
        lastPage: 3,
      }),
    ).toBe(3)
    expect(
      getTargetPage({
        startPage: 2.7,
        page: 2.4,
        velocity: -3,
        index: 2,
        lastPage: 3,
      }),
    ).toBe(1)
  })

  it("goes back when a moving photo is caught and flicked the other way", () => {
    expect(
      getTargetPage({
        startPage: 0.6,
        page: 0.4,
        velocity: -3,
        index: 1,
        lastPage: 3,
      }),
    ).toBe(0)
  })

  it("stays within the first and last photo", () => {
    expect(
      getTargetPage({
        startPage: 0,
        page: -0.2,
        velocity: -5,
        index: 0,
        lastPage: 3,
      }),
    ).toBe(0)
    expect(
      getTargetPage({
        startPage: 3,
        page: 3.2,
        velocity: 5,
        index: 3,
        lastPage: 3,
      }),
    ).toBe(3)
  })
})

describe("shouldDismiss", () => {
  it("ignores a short, slow drag", () => {
    expect(shouldDismiss({ distance: 40, velocity: 0, height: 800 })).toBe(
      false,
    )
  })

  it("dismisses after a long drag in either direction", () => {
    expect(shouldDismiss({ distance: 200, velocity: 0, height: 800 })).toBe(
      true,
    )
    expect(shouldDismiss({ distance: -200, velocity: 0, height: 800 })).toBe(
      true,
    )
  })

  it("dismisses after a short flick", () => {
    expect(shouldDismiss({ distance: 40, velocity: 1000, height: 800 })).toBe(
      true,
    )
  })

  it("stays open when the finger flicks back before release", () => {
    expect(shouldDismiss({ distance: 200, velocity: -3000, height: 800 })).toBe(
      false,
    )
  })
})

describe("rubberBand", () => {
  it("only resists past the ends", () => {
    expect(rubberBand(1.5, 3)).toBe(1.5)
    expect(rubberBand(-0.5, 3)).toBeGreaterThan(-0.5)
    expect(rubberBand(-0.5, 3)).toBeLessThan(0)
    expect(rubberBand(3.5, 3)).toBeLessThan(3.5)
  })

  it("can be undone", () => {
    expect(undoRubberBand(rubberBand(3.4, 3), 3)).toBeCloseTo(3.4)
    expect(undoRubberBand(rubberBand(-0.4, 3), 3)).toBeCloseTo(-0.4)
  })
})

describe("getVelocity", () => {
  it("measures pixels per second", () => {
    const samples = [
      { x: 0, y: 0, time: 0 },
      { x: 50, y: -25, time: 50 },
    ]
    expect(getVelocity(samples, 50)).toEqual({ x: 1000, y: -500 })
  })

  it("is zero when the finger rests before release", () => {
    const samples = [
      { x: 0, y: 0, time: 0 },
      { x: 50, y: 0, time: 50 },
    ]
    expect(getVelocity(samples, 300)).toEqual({ x: 0, y: 0 })
  })
})

describe("stepSpring", () => {
  it("settles on the target without overshooting a fast flick", () => {
    const spring = createSpring(0.2)
    releaseSpring(spring, 1, 100)
    let max = 0
    for (let i = 0; i < 120; i++) {
      stepSpring(spring, 1 / 60, 0.0005)
      max = Math.max(max, spring.value)
    }
    expect(max).toBeLessThanOrEqual(1)
    expect(spring).toEqual({ value: 1, velocity: 0, target: null })
  })
})
