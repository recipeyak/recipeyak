import "yet-another-react-lightbox/styles.css"

import * as stylex from "@stylexjs/stylex"
import { ChevronLeft, ChevronRight, Share, Star, X } from "lucide-react"
import React from "react"
import Lightbox, {
  ControllerRef,
  GenericSlide,
  Slide,
} from "yet-another-react-lightbox"
import Zoom from "yet-another-react-lightbox/plugins/zoom"

import { Button } from "@/components/Buttons"
import { buildGallerySrcSetUrls, formatImg } from "@/url"
import { useGlobalEvent } from "@/useGlobalEvent"
import { XStyle } from "@/xstyle"

const styles = stylex.create({
  root: {
    margin: "auto",
    height: "100%",
  },
  photoLayer: {
    position: "absolute",
    inset: 0,
    height: "100%",
    width: "100%",
    objectFit: "contain",
  },
  notSmallLoaded: {
    filter: "blur(6px)",
  },
  notLargeReady: {
    opacity: 0,
  },
  row: {
    position: "relative",
    display: "flex",
    height: "100%",
    width: "100%",
  },
  column: {
    pointerEvents: "none",
    position: "absolute",
    top: 0,
    display: "grid",
    height: "100%",
    width: "100%",
    flexDirection: "column",
    padding: "0.5rem",
  },
  galleryRow: {
    gridColumnStart: 1,
    gridColumnEnd: -1,
    gridRowStart: 1,
    gridRowEnd: -1,
    marginBottom: "auto",
    display: "flex",
    width: "100%",
    justifyContent: "space-between",
  },
  galleryButton: {
    marginRight: "auto",
  },
  link: {
    pointerEvents: "auto",
    marginLeft: "auto",
    borderRadius: "0.375rem",
    borderStyle: "none",
    paddingInline: "0.75rem",
    paddingBlock: "calc(0.375em - 1px)",
    color: "white",
    boxShadow: "none",
    backdropFilter: "blur(10px)",
    backgroundColor: "rgba(0,0,0,0.46)",
  },
  galleryGalleryButton: {
    marginLeft: "0.5rem",
  },
  navigationRow: {
    marginBlock: "auto",
    display: "flex",
    width: "100%",
    justifyContent: "space-between",
    gridRowStart: 1,
    gridColumnStart: 1,
  },
  nextButton: {
    marginLeft: "auto",
  },
})

function GalleryButton({
  children,
  xstyle,
  onClick,
}: {
  children: React.ReactNode
  xstyle?: XStyle
  onClick?: () => void
}) {
  return (
    <Button onClick={onClick} variant="gradient" xstyle={xstyle}>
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
      <iframe src={url} {...stylex.props(styles.root)} scrolling={"no"} />
    )
  }

  return (
    <>
      {!isLargeReady && backgroundUrl != null && (
        <img
          alt=""
          {...stylex.props(
            styles.photoLayer,
            !isSmallLoaded && styles.notSmallLoaded,
          )}
          src={backgroundUrl}
        />
      )}
      <img
        {...stylex.props(styles.photoLayer)}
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
          {...stylex.props(
            styles.photoLayer,
            !isLargeReady && styles.notLargeReady,
          )}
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
              {...stylex.props(styles.row)}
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
          <div {...stylex.props(styles.column)}>
            <div {...stylex.props(styles.galleryRow)}>
              <GalleryButton xstyle={styles.galleryButton} onClick={onStar}>
                <Star color={starColor} fill={starColor} />
              </GalleryButton>
              <a
                target="_blank"
                rel="noopener noreferrer"
                href={current.url}
                {...stylex.props(styles.link)}
              >
                <Share />
              </a>
              <GalleryButton
                xstyle={styles.galleryGalleryButton}
                onClick={onClose}
              >
                <X />
              </GalleryButton>
            </div>
            <div {...stylex.props(styles.navigationRow)}>
              {hasPrevious && (
                <GalleryButton
                  onClick={() => {
                    controller.current?.prev()
                  }}
                  xstyle={styles.galleryButton}
                >
                  <ChevronLeft />
                </GalleryButton>
              )}
              {hasNext && (
                <GalleryButton
                  onClick={() => {
                    controller.current?.next()
                  }}
                  xstyle={styles.nextButton}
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
