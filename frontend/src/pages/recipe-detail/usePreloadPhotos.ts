import { useEffect } from "react"

import { buildGallerySrcSetUrls, formatImg } from "@/url"

declare global {
  interface Navigator {
    readonly connection?: { readonly saveData?: boolean }
  }
}

const CONCURRENT_DOWNLOADS = 2

function download(url: string, srcSet?: string): Promise<void> {
  return new Promise((resolve) => {
    const img = new Image()
    img.fetchPriority = "low"
    img.onload = () => {
      resolve()
    }
    img.onerror = () => {
      resolve()
    }
    if (srcSet != null) {
      img.srcset = srcSet
    }
    img.src = url
  })
}

async function downloadAll(
  urls: readonly string[],
  signal: AbortSignal,
  start: (url: string) => Promise<void>,
) {
  const queue = [...urls]
  const worker = async () => {
    while (!signal.aborted) {
      const url = queue.shift()
      if (url == null) {
        return
      }
      await start(url)
    }
  }
  await Promise.all(Array.from({ length: CONCURRENT_DOWNLOADS }, worker))
}

export function usePreloadPhotos(
  images: readonly {
    readonly url: string
    readonly contentType: string
    readonly isPrimary: boolean
  }[],
) {
  const photos = images.filter(
    (x) => x.contentType.startsWith("image/") && x.url.startsWith("http"),
  )
  const urlsKey = [
    ...photos.filter((x) => x.isPrimary).map((x) => x.url),
    ...photos.filter((x) => !x.isPrimary).map((x) => x.url),
  ].join("\n")

  useEffect(() => {
    if (urlsKey === "" || navigator.connection?.saveData) {
      return
    }
    const urls = urlsKey.split("\n")
    const controller = new AbortController()
    const { signal } = controller
    void (async () => {
      await downloadAll(urls, signal, (url) => download(formatImg(url)))
      await downloadAll(urls, signal, (url) =>
        download(formatImg(url), buildGallerySrcSetUrls(url)),
      )
    })()
    return () => {
      controller.abort()
    }
  }, [urlsKey])
}
