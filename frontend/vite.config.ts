/// <reference types="vitest" />

import { faviconsPlugin } from "@darkobits/vite-plugin-favicons"
import stylex from "@stylexjs/unplugin"
import react from "@vitejs/plugin-react"
import { createHash } from "crypto"
import fs from "fs"
import path from "path"
import { visualizer } from "rollup-plugin-visualizer"
import { defineConfig } from "vite"

// Serve the production CSP in dev so CSP breakage shows up locally, plus the
// fake S3 from docker-compose-dev.yml, which the browser uploads images to.
function devCsp(): string {
  const conf = fs.readFileSync(
    path.resolve(import.meta.dirname, "../infra/nginx/recipeyak_headers.conf"),
    "utf8",
  )
  const match = conf.match(/^add_header Content-Security-Policy "([^"]+)";$/m)
  if (match == null) {
    throw new Error(
      "Content-Security-Policy not found in infra/nginx/recipeyak_headers.conf",
    )
  }
  return match[1].replace("default-src", "default-src http://localhost:9090")
}

const logoSrc = {
  source: "./src/static/images/logo/recipeyak-logo.svg",
}

// Hash of the generated API types, used to bust the persisted query cache only
// when a response shape changes.
function apiSchemaHash(): string {
  const dir = path.resolve(import.meta.dirname, "src/api")
  const hash = createHash("sha256")
  for (const name of fs.readdirSync(dir).sort()) {
    hash.update(name)
    hash.update(fs.readFileSync(path.join(dir, name)))
  }
  return hash.digest("hex").slice(0, 12)
}

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [
    stylex.vite({
      styleResolution: "application-order",
      aliases: { "@/*": [path.resolve(import.meta.dirname, "./src/*")] },
    }),
    react({ compiler: true }),
    faviconsPlugin({
      icons: {
        favicons: logoSrc,
        appleIcon: logoSrc,
        appleStartup: logoSrc,
      },
    }),
    // This isn't super accurate size wise, but gives a rough idea
    // see: https://github.com/btd/rollup-plugin-visualizer/issues/96
    visualizer(),
  ],
  envPrefix: "FRONTEND_",
  define: {
    "import.meta.env.FRONTEND_API_SCHEMA_HASH": JSON.stringify(apiSchemaHash()),
  },
  resolve: {
    alias: [
      {
        find: "@",
        replacement: path.resolve(import.meta.dirname, "./src"),
      },
    ],
  },
  server: {
    headers: {
      "Content-Security-Policy": devCsp(),
    },
    proxy: {
      // not the string shorthand, which changes the Host header that calendar
      // links are made from
      "/api": { target: "http://127.0.0.1:8001" },
      "/avatar": "https://www.gravatar.com",
    },
  },
  build: {
    sourcemap: true,
  },
  test: {
    // automatically inject describe/it/test into tests
    globals: true,
    // happy-dom is supposed to be faster, but the tests failed when using it.
    environment: "jsdom",
    setupFiles: ["./vitest-setup.ts"],
  },
})
