function capturePage() {
  const inert = document.implementation.createHTMLDocument("")
  const root = inert.importNode(document.documentElement, true)
  const unwanted = [
    "style",
    "link[rel~='stylesheet' i]",
    "svg",
    "input",
    "select",
    "textarea",
    "script:not([type='application/ld+json' i], #__NEXT_DATA__)",
  ]
  for (const element of root.querySelectorAll(unwanted.join())) {
    element.remove()
  }
  for (const element of root.querySelectorAll("[style]")) {
    element.removeAttribute("style")
  }
  return {
    url: document.location.href,
    html: `<!DOCTYPE html>${root.outerHTML}`,
  }
}
