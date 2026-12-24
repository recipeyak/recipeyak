/**
 * ESLint's `no-restricted-syntax`, which oxlint doesn't have.
 *
 * Takes a list of `{ selector, message }`.
 */
const noRestrictedSyntax = {
  meta: {
    schema: {
      type: "array",
      items: {
        type: "object",
        properties: {
          selector: { type: "string" },
          message: { type: "string" },
        },
        required: ["selector", "message"],
        additionalProperties: false,
      },
    },
  },
  create(context) {
    return Object.fromEntries(
      context.options.map(({ selector, message }) => [
        selector,
        (node) => {
          context.report({ node, message })
        },
      ]),
    )
  },
}

export default {
  meta: { name: "local" },
  rules: { "no-restricted-syntax": noRestrictedSyntax },
}
