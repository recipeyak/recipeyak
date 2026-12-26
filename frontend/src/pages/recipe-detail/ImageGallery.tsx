import "yet-another-react-lightbox/styles.css"

import { ChevronLeft, ChevronRight, Share, Star, X } from "lucide-react"
import React from "react"
import Lightbox, {
  ControllerRef,
  GenericSlide,
  Slide,
} from "yet-another-react-lightbox"
import Zoom from "yet-another-react-lightbox/plugins/zoom"

import { clx } from "@/classnames"
import { Button } from "@/components/Buttons"
import { buildGallerySrcSetUrls, formatImg } from "@/url"
import { useGlobalEvent } from "@/useGlobalEvent"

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

type GalleryImage = {
  readonly id: string
  readonly url: string
  readonly backgroundUrl: string | null
  readonly contentType: string
  readonly isPrimary: boolean
}

interface PhotoSlide extends GenericSlide {
  type: "photo"
  image: GalleryImage
}

declare module "yet-another-react-lightbox" {
  interface SlideTypes {
    photo: PhotoSlide
  }
}

const TAP_DISTANCE_PX = 10

const PHOTO_LAYER_CLASS = "absolute inset-0 h-full w-full object-contain"

function Photo({
  url,
  backgroundUrl,
  contentType,
  isCurrent,
  isNearby,
}: {
  url: string
  backgroundUrl: string | null
  contentType: string
  isCurrent: boolean
  isNearby: boolean
}) {
  const [isSmallLoaded, setIsSmallLoaded] = React.useState(false)
  const [loadLarge, setLoadLarge] = React.useState(false)
  const [isLargeReady, setIsLargeReady] = React.useState(false)
  if (
    isNearby &&
    isSmallLoaded &&
    !loadLarge &&
    contentType.startsWith("image/")
  ) {
    setLoadLarge(true)
  }

  if (contentType.startsWith("application/pdf")) {
    if (!isCurrent) {
      return null
    }
    return (
      // tried using <embed /> but it would fail to load the pdf after the
      // dom node was unmounted and remounted
      <iframe
        src={url}
        className="m-auto h-full [@media(pointer:coarse)]:pointer-events-none"
        scrolling={"no"}
      />
    )
  }

  return (
    <>
      {!isLargeReady && backgroundUrl != null && (
        <img
          alt=""
          className={clx(PHOTO_LAYER_CLASS, !isSmallLoaded && "blur-[6px]")}
          src={backgroundUrl}
        />
      )}
      <img
        className={PHOTO_LAYER_CLASS}
        loading="eager"
        decoding="sync"
        src={formatImg(url)}
        onLoad={() => {
          setIsSmallLoaded(true)
        }}
      />
      {loadLarge && (
        <img
          alt=""
          className={clx(PHOTO_LAYER_CLASS, !isLargeReady && "opacity-0")}
          loading="eager"
          decoding="sync"
          src={formatImg(url)}
          srcSet={buildGallerySrcSetUrls(url)}
          onLoad={(e) => {
            const showLarge = () => {
              setIsLargeReady(true)
            }
            void e.currentTarget.decode().then(showLarge, showLarge)
          }}
        />
      )}
    </>
  )
}

export const Gallery = ({
  images,
  index,
  onNavigate,
  onClose,
  onStar,
}: {
  images: readonly GalleryImage[]
  index: number
  onNavigate: (index: number) => void
  onClose: () => void
  onStar: () => void
}) => {
  const controller = React.useRef<ControllerRef>(null)
  const pointerStart = React.useRef({ x: 0, y: 0 })
  const slides = React.useMemo(
    () => images.map((image): PhotoSlide => ({ type: "photo", image })),
    [images],
  )

  const current = images[index]
  const hasPrevious = index > 0
  const hasNext = index < images.length - 1

  // navigate forward and back depending on horizontal click position.
  const onClick = (e: React.MouseEvent) => {
    const distance = Math.hypot(
      e.clientX - pointerStart.current.x,
      e.clientY - pointerStart.current.y,
    )
    if (distance > TAP_DISTANCE_PX) {
      return
    }
    if (e.clientX / window.innerWidth > 0.5) {
      controller.current?.next()
    } else {
      controller.current?.prev()
    }
  }

  useGlobalEvent({
    keyDown: (e) => {
      if (e.key === "Escape") {
        onClose()
      }
    },
  })

  const starColor = current.isPrimary ? "#ffbf00" : undefined
  return (
    <Lightbox
      open
      close={onClose}
      className="[&.yarl\_\_portal\_open]:transition-none"
      index={index}
      slides={slides}
      plugins={[Zoom]}
      on={{
        view: (view) => {
          if (view.index !== index) {
            onNavigate(view.index)
          }
        },
      }}
      carousel={{ finite: true, padding: 0, spacing: 20 }}
      animation={{ navigation: 0 }}
      noScroll={{ disabled: true }}
      controller={{
        ref: controller,
        closeOnEscape: false,
        closeOnPullDown: true,
        closeOnPullUp: true,
      }}
      zoom={{
        supports: ["photo"],
        maxZoom: (slide: Slide) =>
          slide.type === "photo" && slide.image.contentType.startsWith("image/")
            ? 4
            : 1,
        doubleTapDelay: 0,
        doubleClickDelay: 0,
      }}
      toolbar={{ buttons: [] }}
      styles={{
        root: { "--yarl__portal_zindex": 950 },
        container: { backgroundColor: "rgba(0, 0, 0, 0.8)" },
      }}
      render={{
        buttonPrev: () => null,
        buttonNext: () => null,
        buttonZoom: () => null,
        slide: ({ slide, offset, zoom = 1 }) =>
          slide.type === "photo" ? (
            <div
              className="relative flex h-full w-full"
              aria-label="view other image"
              onPointerDown={(e) => {
                pointerStart.current = { x: e.clientX, y: e.clientY }
              }}
              onClick={zoom > 1 ? undefined : onClick}
            >
              <Photo
                url={slide.image.url}
                backgroundUrl={slide.image.backgroundUrl}
                contentType={slide.image.contentType}
                isCurrent={offset === 0}
                isNearby={Math.abs(offset) <= 1}
              />
            </div>
          ) : null,
        controls: () => (
          <div className="pointer-events-none absolute top-0 grid h-full w-full flex-col p-2">
            <div className="col-span-full row-span-full mb-auto flex w-full justify-between">
              <GalleryButton className="mr-auto" onClick={onStar}>
                <Star color={starColor} fill={starColor} />
              </GalleryButton>
              <a
                target="_blank"
                rel="noopener noreferrer"
                href={current.url}
                className="pointer-events-auto ml-auto rounded-md !border-none px-3 py-[calc(0.375em-1px)] text-white !shadow-none backdrop-blur-[10px] [background-color:rgba(0,0,0,0.46)]"
              >
                <Share />
              </a>
              <GalleryButton className="ml-2" onClick={onClose}>
                <X />
              </GalleryButton>
            </div>
            <div className="my-auto flex w-full justify-between [grid-area:1/1]">
              {hasPrevious && (
                <GalleryButton
                  onClick={() => {
                    controller.current?.prev()
                  }}
                  className="mr-auto"
                >
                  <ChevronLeft />
                </GalleryButton>
              )}
              {hasNext && (
                <GalleryButton
                  onClick={() => {
                    controller.current?.next()
                  }}
                  className="ml-auto"
                >
                  <ChevronRight />
                </GalleryButton>
              )}
            </div>
          </div>
        ),
      }}
    />
  )
}
