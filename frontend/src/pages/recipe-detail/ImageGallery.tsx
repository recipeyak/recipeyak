import { ChevronLeft, ChevronRight, Share, Star, X } from "lucide-react"
import React from "react"

import { clx } from "@/classnames"
import { Button } from "@/components/Buttons"
import { buildGallerySrcSetUrls, formatImg } from "@/url"

function GalleryButton({
  children,
  className,
  onClick,
}: {
  children: React.ReactNode
  className?: string
  onClick?: () => void
}) {
  return (
    <Button onClick={onClick} variant="gradient" className={className}>
      {children}
    </Button>
  )
}

type GalleryItem = {
  readonly url: string
  readonly contentType: string
}

function GalleryImage({
  url,
  contentType,
  isCurrent,
}: GalleryItem & { isCurrent: boolean }) {
  const [loaded, setLoaded] = React.useState(false)
  const [useSrcSet, setUseSrcSet] = React.useState(false)
  React.useEffect(() => {
    // The common imigx format `src` will be in browser cache from the
    // initial recipe page load. Once loaded, we upgrade to a larger image by
    // setting the `srcset`.
    //
    // We can't set the `srcset` initially, because Safari will show
    // no image until it loads a larger image. By setting the `src`
    // and waiting to set `srcset`, we'll see an image immediately in
    // the gallery, served from cache.
    //
    // We only upgrade the image being viewed, not the neighbors we render
    // for swiping, to avoid downloading large images unnecessarily.
    if (isCurrent && loaded && contentType.startsWith("image/")) {
      setUseSrcSet(true)
    }
  }, [isCurrent, loaded, contentType])

  if (contentType.startsWith("application/pdf")) {
    if (!isCurrent) {
      return null
    }
    // tried using <embed /> but it would fail to load the pdf after the
    // dom node was unmounted and remounted
    return (
      <iframe
        src={url}
        // eslint-disable-next-line no-restricted-syntax
        style={{ margin: "auto", height: "100%" }}
        scrolling={"no"}
      />
    )
  }
  return (
    <img
      // One problem with this is if images are too small, they'll get stretched by
      // the height 100%.
      //
      // Without stetching, images in Chrome will appear small and the jump to their
      // larger size when a larger srcset image is loaded.
      className="m-auto h-full select-none object-contain"
      loading="eager"
      draggable={false}
      src={formatImg(url)}
      srcSet={useSrcSet ? buildGallerySrcSetUrls(url) : undefined}
      onLoad={() => {
        setLoaded(true)
      }}
    />
  )
}

// How long the snap / dismiss animations take after releasing a swipe.
const SETTLE_MS = 250
const SETTLE_EASING = "cubic-bezier(0.2, 0.8, 0.2, 1)"
// Movement (px) before we decide whether a gesture is horizontal or vertical.
const AXIS_LOCK_THRESHOLD = 10
// Velocity (px/ms) that counts as a flick, even when the distance is short.
const FLICK_VELOCITY = 0.4

type DragState = {
  dx: number
  dy: number
  axis: "x" | "y" | null
  animate: boolean
}

const RESTING: DragState = { dx: 0, dy: 0, axis: null, animate: false }

type Gesture = {
  pointerId: number
  startX: number
  startY: number
  lastX: number
  lastY: number
  lastT: number
  vx: number
  vy: number
  axis: "x" | "y" | null
}

/**
 * Touch gestures modeled after the iOS Photos app:
 *  - swipe left / right to move between images, following the finger
 *  - swipe up / down to dismiss, fading out the backdrop as you drag
 */
function useSwipeGestures({
  hasNext,
  hasPrevious,
  onNext,
  onPrevious,
  onClose,
}: {
  hasNext: boolean
  hasPrevious: boolean
  onNext: () => void
  onPrevious: () => void
  onClose: () => void
}) {
  const [drag, setDrag] = React.useState<DragState>(RESTING)
  const gesture = React.useRef<Gesture | null>(null)
  const settling = React.useRef(false)
  const suppressClick = React.useRef(false)
  const settleTimeout = React.useRef<ReturnType<typeof setTimeout>>()

  React.useEffect(() => () => { clearTimeout(settleTimeout.current); }, [])

  const settle = (target: DragState, then?: () => void) => {
    settling.current = true
    setDrag({ ...target, animate: true })
    settleTimeout.current = setTimeout(() => {
      // React batches these, so the new image is rendered in the center at
      // the same time as we reset the offset, without a flash.
      then?.()
      setDrag(RESTING)
      settling.current = false
    }, SETTLE_MS)
  }

  const onPointerDown = (e: React.PointerEvent) => {
    // Mouse users get click-to-navigate and the arrow keys instead.
    if (e.pointerType === "mouse" || settling.current) {
      return
    }
    suppressClick.current = false
    if (gesture.current != null) {
      // A second finger, probably a pinch. Bail out of the gesture.
      gesture.current = null
      settle({ ...RESTING, axis: drag.axis })
      return
    }
    gesture.current = {
      pointerId: e.pointerId,
      startX: e.clientX,
      startY: e.clientY,
      lastX: e.clientX,
      lastY: e.clientY,
      lastT: e.timeStamp,
      vx: 0,
      vy: 0,
      axis: null,
    }
  }

  const onPointerMove = (e: React.PointerEvent) => {
    const g = gesture.current
    if (g == null || g.pointerId !== e.pointerId) {
      return
    }
    const dt = e.timeStamp - g.lastT
    if (dt > 0) {
      g.vx = 0.8 * ((e.clientX - g.lastX) / dt) + 0.2 * g.vx
      g.vy = 0.8 * ((e.clientY - g.lastY) / dt) + 0.2 * g.vy
    }
    g.lastX = e.clientX
    g.lastY = e.clientY
    g.lastT = e.timeStamp

    let dx = e.clientX - g.startX
    const dy = e.clientY - g.startY
    if (g.axis == null) {
      if (Math.hypot(dx, dy) < AXIS_LOCK_THRESHOLD) {
        return
      }
      g.axis = Math.abs(dx) > Math.abs(dy) ? "x" : "y"
      e.currentTarget.setPointerCapture(e.pointerId)
    }
    if (g.axis === "x") {
      // rubber band when there's nothing to swipe to
      if ((dx > 0 && !hasPrevious) || (dx < 0 && !hasNext)) {
        dx = dx * 0.3
      }
      setDrag({ dx, dy: 0, axis: "x", animate: false })
    } else {
      setDrag({ dx, dy, axis: "y", animate: false })
    }
  }

  const onPointerEnd = (e: React.PointerEvent) => {
    const g = gesture.current
    if (g == null || g.pointerId !== e.pointerId) {
      return
    }
    gesture.current = null
    if (g.axis == null) {
      // a tap, let the click handler deal with it
      return
    }
    suppressClick.current = true
    const cancelled = e.type === "pointercancel"
    // finger stopped before lifting, so it's not a flick
    const isStale = e.timeStamp - g.lastT > 100
    const vx = isStale ? 0 : g.vx
    const vy = isStale ? 0 : g.vy

    if (g.axis === "x") {
      const width = window.innerWidth
      const dx = e.clientX - g.startX
      const goNext =
        hasNext && dx < 0 && (dx < -width * 0.25 || vx < -FLICK_VELOCITY)
      const goPrevious =
        hasPrevious && dx > 0 && (dx > width * 0.25 || vx > FLICK_VELOCITY)
      if (!cancelled && goNext) {
        settle({ ...RESTING, axis: "x", dx: -width }, onNext)
      } else if (!cancelled && goPrevious) {
        settle({ ...RESTING, axis: "x", dx: width }, onPrevious)
      } else {
        settle({ ...RESTING, axis: "x" })
      }
      return
    }

    const height = window.innerHeight
    const dx = e.clientX - g.startX
    const dy = e.clientY - g.startY
    const dismiss =
      Math.abs(dy) > height * 0.15 ||
      (Math.abs(vy) > FLICK_VELOCITY && Math.sign(vy) === Math.sign(dy))
    if (!cancelled && dismiss) {
      settle(
        { axis: "y", animate: true, dx, dy: Math.sign(dy) * height },
        onClose,
      )
    } else {
      settle({ ...RESTING, axis: "y" })
    }
  }

  const onClickCapture = (e: React.MouseEvent) => {
    // Some browsers fire a click after a short swipe, don't treat it as a tap.
    if (suppressClick.current) {
      suppressClick.current = false
      e.stopPropagation()
      e.preventDefault()
    }
  }

  return {
    drag,
    handlers: {
      onPointerDown,
      onPointerMove,
      onPointerUp: onPointerEnd,
      onPointerCancel: onPointerEnd,
      onClickCapture,
    },
  }
}

export const Gallery = (props: {
  onClose: () => void
  current: GalleryItem
  previous: GalleryItem | null
  next: GalleryItem | null
  readonly isPrimary: boolean
  onNext: () => void
  onPrevious: () => void
  onStar: () => void
}) => {
  const hasNext = props.next != null
  const hasPrevious = props.previous != null

  // navigate forward and back depending on horizontal click position.
  const onClick = (e: React.MouseEvent) => {
    const isRight = e.screenX / window.screen.width > 0.5
    const isLeft = !isRight
    if (hasNext && isRight) {
      props.onNext()
    }
    if (hasPrevious && isLeft) {
      props.onPrevious()
    }
  }

  const { drag, handlers } = useSwipeGestures({
    hasNext,
    hasPrevious,
    onNext: props.onNext,
    onPrevious: props.onPrevious,
    onClose: props.onClose,
  })

  const transition = (property: string) =>
    drag.animate ? `${property} ${SETTLE_MS}ms ${SETTLE_EASING}` : "none"

  // 0 → 1 as the image is dragged towards dismissal
  const dismissProgress =
    drag.axis === "y"
      ? Math.min(Math.abs(drag.dy) / (window.innerHeight / 2), 1)
      : 0

  const slots = [
    { item: props.previous, key: "previous" },
    { item: props.current, key: "current" },
    { item: props.next, key: "next" },
  ] as const

  const starColor = props.isPrimary ? "#ffbf00" : undefined
  return (
    // This needs to be above the RecipeBanner's z-index
    <div className="fixed left-0 top-0 z-[950] h-full w-full touch-none overflow-hidden !opacity-100">
      <div
        className="left-0 top-0 h-full w-full bg-[#000]"
        // eslint-disable-next-line no-restricted-syntax
        style={{
          opacity: 0.8 * (1 - dismissProgress),
          transition: transition("opacity"),
        }}
      />
      <div className="absolute left-0 top-0 h-full w-full">
        <div
          className="flex h-full"
          onClick={onClick}
          aria-label="view other image"
          // eslint-disable-next-line no-restricted-syntax
          style={{
            width: "300vw",
            transform: `translateX(calc(-100vw + ${
              drag.axis === "x" ? drag.dx : 0
            }px))`,
            transition: transition("transform"),
          }}
          {...handlers}
        >
          {slots.map(({ item, key }) => {
            const isCurrent = key === "current"
            return (
              <div
                // Key by URL so the DOM node (and loaded image) is reused
                // when an image moves from the side into the center.
                key={item?.url ?? key}
                className={clx(
                  "flex h-full w-screen shrink-0",
                  isCurrent && "will-change-transform",
                )}
                // eslint-disable-next-line no-restricted-syntax
                style={
                  isCurrent && drag.axis === "y"
                    ? {
                        transform: `translate(${drag.dx}px, ${
                          drag.dy
                        }px) scale(${1 - 0.3 * dismissProgress})`,
                        transition: transition("transform"),
                      }
                    : undefined
                }
              >
                {item != null && (
                  <GalleryImage
                    url={item.url}
                    contentType={item.contentType}
                    isCurrent={isCurrent}
                  />
                )}
              </div>
            )
          })}
        </div>
        <div
          className="pointer-events-none absolute top-0 grid h-full w-full flex-col p-2 transition-opacity"
          // eslint-disable-next-line no-restricted-syntax
          style={{ opacity: drag.axis != null ? 0 : 1 }}
        >
          <div className="col-span-full row-span-full mb-auto flex w-full justify-between">
            <GalleryButton className="mr-auto" onClick={props.onStar}>
              <Star color={starColor} fill={starColor} />
            </GalleryButton>
            <a
              target="_blank"
              rel="noopener noreferrer"
              href={props.current.url}
              className="pointer-events-auto ml-auto rounded-md !border-none px-3 py-[calc(0.375em-1px)] text-white !shadow-none backdrop-blur-[10px] [background-color:rgba(0,0,0,0.46)]"
            >
              <Share />
            </a>
            <GalleryButton className="ml-2" onClick={props.onClose}>
              <X />
            </GalleryButton>
          </div>
          <div className="my-auto flex w-full justify-between [grid-area:1/1]">
            {hasPrevious && (
              <GalleryButton onClick={props.onPrevious} className="mr-auto">
                <ChevronLeft />
              </GalleryButton>
            )}
            {hasNext && (
              <GalleryButton onClick={props.onNext} className="ml-auto">
                <ChevronRight />
              </GalleryButton>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}
