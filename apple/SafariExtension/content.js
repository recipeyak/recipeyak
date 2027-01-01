if (window.top === window) {
  safari.self.addEventListener("message", (event) => {
    if (event.name === "capture") {
      safari.extension.dispatchMessage("captured", {
        id: event.message.id,
        ...capturePage(),
      })
    }
  })
}
