import { useEffect } from "react"
import { preload } from "react-dom"

import { buildGallerySrcSetUrls, formatImg } from "@/url"

declare global {
  interface Navigator {
    readonly connection?: { readonly saveData?: boolean }
  }
}

function waitForImage(url: string): Promise<void> {
  return new Promise((resolve) => {
    const img = new Image()
    img.onload = () => {
      resolve()
    }
    img.onerror = () => {
      resolve()
    }
    img.src = url
  })
}

export function usePreloadPhotos(
  images: readonly {
    readonly url: string
    readonly contentType: string
    readonly isPrimary: boolean
  }[],
) {
  useEffect(() => {
    if (navigator.connection?.saveData) {
      return
    }
    const photos = images.filter(
      (x) => x.contentType.startsWith("image/") && x.url.startsWith("http"),
    )
    const urls = [
      ...photos.filter((x) => x.isPrimary),
      ...photos.filter((x) => !x.isPrimary),
    ].map((x) => x.url)

    let isCancelled = false
    const preloadPhotos = async () => {
      const [mainPhoto, ...otherPhotos] = urls.map((url) => formatImg(url))
      if (mainPhoto == null) {
        return
      }
      await waitForImage(mainPhoto)
      await Promise.all(otherPhotos.map(waitForImage))
      if (isCancelled) {
        return
      }
      for (const url of urls) {
        preload(formatImg(url), {
          as: "image",
          imageSrcSet: buildGallerySrcSetUrls(url),
          fetchPriority: "low",
        })
      }
    }
    void preloadPhotos()
    return () => {
      isCancelled = true
    }
  }, [images])
}
