import { ChevronLeft, ChevronRight, Share, Star, X } from "lucide-react"
import React from "react"

import { clx } from "@/classnames"
import { Button } from "@/components/Buttons"
import {
  PHOTO_GAP_PX,
  useGallerySwipe,
} from "@/pages/recipe-detail/useGallerySwipe"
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

type GalleryImage = {
  readonly id: string
  readonly url: string
  readonly contentType: string
  readonly isPrimary: boolean
}

function Photo({
  url,
  contentType,
  isCurrent,
}: {
  url: string
  contentType: string
  isCurrent: boolean
}) {
  const [isLoaded, setIsLoaded] = React.useState(false)
  const [showLarge, setShowLarge] = React.useState(false)
  if (isCurrent && isLoaded && !showLarge && contentType.startsWith("image/")) {
    setShowLarge(true)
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
    <img
      // One problem with this is if images are too small, they'll get stretched by
      // the height 100%.
      //
      // Without stetching, images in Chrome will appear small and the jump to their
      // larger size when a larger srcset image is loaded.
      className="m-auto h-full object-contain"
      loading="eager"
      src={formatImg(url)}
      // The common imigx format `src` will be in browser cache from the
      // initial recipe page load. onLoad should then trigger loading a
      // larger image by setting the `srcset`.
      //
      // We can't set the `srcset` initially, because Safari will show
      // no image until it loads a larger image. By setting the `src`
      // and waiting to set `srcset`, we'll see an image immediately in
      // the gallery, served from cache.
      srcSet={showLarge ? buildGallerySrcSetUrls(url) : undefined}
      onLoad={() => {
        setIsLoaded(true)
      }}
    />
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
  const current = images[index]
  const hasPrevious = index > 0
  const hasNext = index < images.length - 1

  const { trackRef, photoRef, backdropRef, controlsRef, isZoomed, handlers } =
    useGallerySwipe({ index, count: images.length, onNavigate, onClose })

  // navigate forward and back depending on horizontal click position.
  const onClick = (e: React.MouseEvent) => {
    const isRight = e.screenX / window.screen.width > 0.5
    if (hasNext && isRight) {
      onNavigate(index + 1)
    }
    if (hasPrevious && !isRight) {
      onNavigate(index - 1)
    }
  }

  const starColor = current.isPrimary ? "#ffbf00" : undefined
  return (
    // This needs to be above the RecipeBanner's z-index
    <div className="fixed left-0 top-0 z-[950] h-full w-full overflow-hidden !opacity-100">
      <div
        ref={backdropRef}
        className="left-0 top-0 h-full w-full bg-[#000] opacity-[0.8]"
      />
      <div className="absolute left-0 top-0 h-full w-full">
        <div
          className={clx(
            "h-full",
            isZoomed ? "touch-auto" : "touch-pinch-zoom",
          )}
          onClick={onClick}
          aria-label="view other image"
          {...handlers}
        >
          <div ref={trackRef} className="relative h-full will-change-transform">
            {images.map((image, i) =>
              Math.abs(i - index) > 2 ? null : (
                <div
                  key={image.id}
                  ref={i === index ? photoRef : undefined}
                  className="absolute top-0 flex h-full w-full"
                  // oxlint-disable-next-line local/no-restricted-syntax
                  style={{ left: `calc(${i} * (100% + ${PHOTO_GAP_PX}px))` }}
                >
                  <Photo
                    url={image.url}
                    contentType={image.contentType}
                    isCurrent={i === index}
                  />
                </div>
              ),
            )}
          </div>
        </div>
        <div
          ref={controlsRef}
          className="pointer-events-none absolute top-0 grid h-full w-full flex-col p-2"
        >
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
                  onNavigate(index - 1)
                }}
                className="mr-auto"
              >
                <ChevronLeft />
              </GalleryButton>
            )}
            {hasNext && (
              <GalleryButton
                onClick={() => {
                  onNavigate(index + 1)
                }}
                className="ml-auto"
              >
                <ChevronRight />
              </GalleryButton>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}
