import ReactDOM from "react-dom/client"

import App from "@/components/App"
import { themeInit } from "@/theme"

themeInit()

// oxlint-disable-next-line typescript/no-non-null-assertion
ReactDOM.createRoot(document.getElementById("root")!).render(<App />)
