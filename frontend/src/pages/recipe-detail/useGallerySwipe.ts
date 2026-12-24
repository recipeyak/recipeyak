import React from "react"

import {
  createSpring,
  getTargetPage,
  getVelocity,
  holdSpring,
  releaseSpring,
  rubberBand,
  Sample,
  shouldDismiss,
  stepSpring,
  undoRubberBand,
} from "@/pages/recipe-detail/gallerySwipe"

export const PHOTO_GAP_PX = 20

const AXIS_LOCK_PX = 10
const DISMISS_SCALE = 0.3
const BACKDROP_OPACITY = 0.8
const MAX_FRAME_SECONDS = 1 / 30

type Gesture = {
  pointerId: number
  axis: "x" | "y" | null
  startX: number
  startY: number
  samples: Sample[]
  page: number
  distance: number
  anchorX: number
  anchorY: number
}

function getScale(progress: number): number {
  return 1 - DISMISS_SCALE * progress
}

function prefersReducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches
}

function subscribeToZoom(onChange: () => void) {
  window.visualViewport?.addEventListener("resize", onChange)
  return () => {
    window.visualViewport?.removeEventListener("resize", onChange)
  }
}

function getIsZoomed(): boolean {
  return (window.visualViewport?.scale ?? 1) > 1.01
}

export function useGallerySwipe({
  index,
  count,
  onNavigate,
  onClose,
}: {
  index: number
  count: number
  onNavigate: (index: number) => void
  onClose: () => void
}) {
  const trackRef = React.useRef<HTMLDivElement>(null)
  const photoRef = React.useRef<HTMLDivElement>(null)
  const backdropRef = React.useRef<HTMLDivElement>(null)
  const controlsRef = React.useRef<HTMLDivElement>(null)

  const springs = React.useRef({
    page: createSpring(index),
    x: createSpring(0),
    y: createSpring(0),
    progress: createSpring(0),
  })
  const frame = React.useRef<number | null>(null)
  const gesture = React.useRef<Gesture | null>(null)
  const dismissing = React.useRef(false)
  const suppressClick = React.useRef(false)
  const onCloseRef = React.useRef(onClose)
  const isZoomed = React.useSyncExternalStore(subscribeToZoom, getIsZoomed)

  React.useLayoutEffect(() => {
    onCloseRef.current = onClose
  }, [onClose])

  const paint = React.useCallback(() => {
    const { page, x, y, progress } = springs.current
    const shown = Math.max(0, Math.min(1, progress.value))
    if (trackRef.current != null) {
      trackRef.current.style.transform = `translateX(calc(${-page.value} * (100% + ${PHOTO_GAP_PX}px)))`
    }
    if (photoRef.current != null) {
      photoRef.current.style.transform = `translate(${x.value}px, ${y.value}px) scale(${getScale(shown)})`
    }
    if (backdropRef.current != null) {
      backdropRef.current.style.opacity = String(BACKDROP_OPACITY * (1 - shown))
    }
    if (controlsRef.current != null) {
      controlsRef.current.style.opacity = String(Math.max(0, 1 - shown * 4))
    }
  }, [])

  const stop = React.useCallback(() => {
    if (frame.current != null) {
      cancelAnimationFrame(frame.current)
      frame.current = null
    }
  }, [])

  const animate = React.useCallback(() => {
    stop()
    const { page, x, y, progress } = springs.current
    const all = [page, x, y, progress]
    if (prefersReducedMotion()) {
      if (dismissing.current) {
        onCloseRef.current()
        return
      }
      for (const spring of all) {
        spring.value = spring.target ?? spring.value
        holdSpring(spring)
      }
      paint()
      return
    }
    let last = performance.now()
    const tick = (now: number) => {
      const seconds = Math.max(
        0,
        Math.min(MAX_FRAME_SECONDS, (now - last) / 1000),
      )
      last = now
      stepSpring(page, seconds, 0.0005)
      stepSpring(x, seconds, 0.2)
      stepSpring(y, seconds, 0.2)
      stepSpring(progress, seconds, 0.001)
      paint()
      if (
        dismissing.current &&
        Math.abs(y.value) >= window.innerHeight * 0.95
      ) {
        frame.current = null
        onCloseRef.current()
        return
      }
      frame.current = all.some((spring) => spring.target != null)
        ? requestAnimationFrame(tick)
        : null
    }
    frame.current = requestAnimationFrame(tick)
  }, [paint, stop])

  React.useLayoutEffect(() => {
    const { page, x, y, progress } = springs.current
    if ((page.target ?? page.value) !== index) {
      stop()
      gesture.current = null
      dismissing.current = false
      page.value = index
      for (const spring of [x, y, progress]) {
        spring.value = 0
      }
      for (const spring of [page, x, y, progress]) {
        holdSpring(spring)
      }
    }
    paint()
    const photo = photoRef.current
    return () => {
      photo?.style.removeProperty("transform")
    }
  }, [index, paint, stop])

  React.useEffect(() => stop, [stop])

  const settlePhoto = (velocity: { x: number; y: number }) => {
    const { x, y, progress } = springs.current
    dismissing.current = false
    releaseSpring(x, 0, velocity.x)
    releaseSpring(y, 0, velocity.y)
    releaseSpring(progress, 0, 0)
  }

  const settlePage = (target: number, velocity: number) => {
    releaseSpring(springs.current.page, target, velocity)
    if (target !== index) {
      onNavigate(target)
    }
  }

  const dismiss = (direction: number, velocity: { x: number; y: number }) => {
    const { x, y, progress } = springs.current
    dismissing.current = true
    releaseSpring(x, x.value + velocity.x * 0.1, velocity.x)
    y.velocity = velocity.y
    y.target = direction * window.innerHeight * 1.1
    releaseSpring(progress, 1, 0)
  }

  const onPointerDown = (e: React.PointerEvent) => {
    suppressClick.current = false
    if (e.pointerType === "mouse" || isZoomed) {
      return
    }
    if (gesture.current != null) {
      gesture.current = null
      suppressClick.current = true
      settlePhoto({ x: 0, y: 0 })
      settlePage(index, 0)
      animate()
      return
    }
    if (!e.isPrimary) {
      return
    }
    const { page, x, y, progress } = springs.current
    const caughtPhoto = y.value !== 0
    suppressClick.current = frame.current != null
    stop()
    dismissing.current = false
    const scale = getScale(progress.value)
    gesture.current = {
      pointerId: e.pointerId,
      axis: caughtPhoto ? "y" : null,
      startX: e.clientX,
      startY: e.clientY,
      samples: [{ x: e.clientX, y: e.clientY, time: e.timeStamp }],
      page: undoRubberBand(page.value, count - 1),
      distance: (Math.sign(y.value) * progress.value * window.innerHeight) / 2,
      anchorX: (e.clientX - window.innerWidth / 2 - x.value) / scale,
      anchorY: (e.clientY - window.innerHeight / 2 - y.value) / scale,
    }
  }

  const onPointerMove = (e: React.PointerEvent) => {
    const g = gesture.current
    if (g == null || g.pointerId !== e.pointerId) {
      return
    }
    g.samples = [
      ...g.samples.slice(-20),
      { x: e.clientX, y: e.clientY, time: e.timeStamp },
    ]
    const { page, x, y, progress } = springs.current
    if (g.axis == null) {
      const movedX = Math.abs(e.clientX - g.startX)
      const movedY = Math.abs(e.clientY - g.startY)
      if (Math.max(movedX, movedY) < AXIS_LOCK_PX) {
        return
      }
      g.axis = movedX > movedY ? "x" : "y"
      g.startX = e.clientX
      g.startY = e.clientY
      g.anchorX = e.clientX - window.innerWidth / 2
      g.anchorY = e.clientY - window.innerHeight / 2
      e.currentTarget.setPointerCapture(e.pointerId)
      if (g.axis === "y" && page.target != null) {
        animate()
      }
    }
    suppressClick.current = true
    if (g.axis === "x") {
      const pageWidth = window.innerWidth + PHOTO_GAP_PX
      holdSpring(page)
      page.value = rubberBand(
        g.page - (e.clientX - g.startX) / pageWidth,
        count - 1,
      )
    } else {
      const distance = g.distance + e.clientY - g.startY
      for (const spring of [x, y, progress]) {
        holdSpring(spring)
      }
      progress.value = Math.min(
        1,
        Math.abs(distance) / (window.innerHeight / 2),
      )
      const scale = getScale(progress.value)
      x.value = e.clientX - window.innerWidth / 2 - g.anchorX * scale
      y.value = e.clientY - window.innerHeight / 2 - g.anchorY * scale
    }
    paint()
  }

  const onPointerEnd = (e: React.PointerEvent) => {
    const g = gesture.current
    if (g == null || g.pointerId !== e.pointerId) {
      return
    }
    gesture.current = null
    const cancelled = e.type === "pointercancel"
    const velocity = cancelled
      ? { x: 0, y: 0 }
      : getVelocity(g.samples, e.timeStamp)

    if (g.axis == null) {
      animate()
      return
    }
    if (g.axis === "y") {
      const distance = g.distance + e.clientY - g.startY
      if (
        !cancelled &&
        shouldDismiss({
          distance,
          velocity: velocity.y,
          height: window.innerHeight,
        })
      ) {
        dismiss(Math.sign(distance), velocity)
      } else {
        settlePhoto(velocity)
      }
    } else {
      const { page } = springs.current
      const pageVelocity = -velocity.x / (window.innerWidth + PHOTO_GAP_PX)
      settlePage(
        cancelled
          ? index
          : getTargetPage({
              startPage: g.page,
              page: page.value,
              velocity: pageVelocity,
              index,
              lastPage: count - 1,
            }),
        pageVelocity,
      )
    }
    animate()
  }

  const onClickCapture = (e: React.MouseEvent) => {
    if (suppressClick.current) {
      suppressClick.current = false
      e.stopPropagation()
    }
  }

  return {
    trackRef,
    photoRef,
    backdropRef,
    controlsRef,
    isZoomed,
    handlers: {
      onPointerDown,
      onPointerMove,
      onPointerUp: onPointerEnd,
      onPointerCancel: onPointerEnd,
      onClickCapture,
    },
  }
}
