import {
  ActivityEvent,
  buildActivityRows,
  groupRowsByDay,
} from "@/pages/index/activityRows"

const MAYA = { id: 1, name: "Maya", email: "maya@example.com", avatar_url: "" }
const SAM = { id: 2, name: "Sam", email: "sam@example.com", avatar_url: "" }

let nextId = 0
function event(
  action: ActivityEvent["action"],
  createdBy: ActivityEvent["createdBy"],
  recipeId: number,
  created: string,
  note?: { text: string; photos?: number },
): ActivityEvent {
  nextId += 1
  return {
    id: `event-${nextId}`,
    action,
    created,
    createdBy,
    recipe: {
      id: recipeId,
      name: `Recipe ${recipeId}`,
      author: null,
      archivedAt: null,
      primaryImage: null,
    },
    note:
      note != null
        ? {
            id: nextId,
            text: note.text,
            attachments: Array.from({ length: note.photos ?? 0 }, (_, id) => ({
              id,
              url: "",
              backgroundUrl: null,
              contentType: "image/jpeg",
            })),
          }
        : null,
  }
}

test("recipes someone added in a day become one row", () => {
  const rows = buildActivityRows([
    event("created", MAYA, 5, "2026-11-25T18:07:00Z"),
    event("created", SAM, 4, "2026-11-25T17:50:00Z"),
    event("created", MAYA, 3, "2026-11-25T16:00:00Z"),
    event("created", MAYA, 2, "2026-11-24T16:00:00Z"),
  ])

  expect(rows).toMatchObject([
    {
      type: "added",
      created: "2026-11-25T18:07:00Z",
      verb: "added two recipes",
      users: [MAYA],
      recipes: [{ id: 5 }, { id: 3 }],
    },
    { type: "recipe", verb: "added a recipe", users: [SAM], recipe: { id: 4 } },
    {
      type: "recipe",
      verb: "added a recipe",
      users: [MAYA],
      recipe: { id: 2 },
    },
  ])
})

test("comments on a recipe in a day become one row, oldest comment first", () => {
  const rows = buildActivityRows([
    event("commented", SAM, 1, "2026-12-01T18:00:00Z", { text: "Yes!" }),
    event("commented", MAYA, 1, "2026-12-01T17:00:00Z", { text: "Good?" }),
    event("commented", MAYA, 1, "2026-11-30T17:00:00Z", { text: "Making it" }),
  ])

  expect(rows).toMatchObject([
    {
      verb: "commented",
      users: [SAM, MAYA],
      comments: [{ text: "Good?" }, { text: "Yes!" }],
    },
    { verb: "commented", users: [MAYA], comments: [{ text: "Making it" }] },
  ])
})

test("an archive is shown with its reason", () => {
  const rows = buildActivityRows([
    event("commented", MAYA, 1, "2026-12-12T17:57:30Z", { text: "Too salty" }),
    event("archived", MAYA, 1, "2026-12-12T17:57:00Z"),
  ])

  expect(rows).toMatchObject([
    {
      verb: "archived a recipe",
      users: [MAYA],
      comments: [{ text: "Too salty" }],
    },
  ])
})

test("a recipe with a comment isn't merged with others added that day", () => {
  const rows = buildActivityRows([
    event("commented", SAM, 2, "2026-12-19T19:23:00Z", { text: "", photos: 1 }),
    event("created", MAYA, 2, "2026-12-19T19:21:00Z"),
    event("created", MAYA, 1, "2026-12-19T18:00:00Z"),
  ])

  expect(rows).toMatchObject([
    {
      type: "recipe",
      verb: "added a recipe",
      users: [MAYA],
      recipe: { id: 2 },
    },
    { type: "recipe", verb: "added a recipe", recipe: { id: 1 } },
  ])
})

test("photos without text", () => {
  const rows = buildActivityRows([
    event("commented", SAM, 2, "2026-12-19T19:23:00Z", { text: "", photos: 1 }),
    event("commented", SAM, 1, "2026-12-18T19:23:00Z", { text: "", photos: 2 }),
  ])

  expect(rows).toMatchObject([
    { verb: "added a photo" },
    { verb: "added photos" },
  ])
})

test("events from an unknown user", () => {
  const rows = buildActivityRows([
    event("created", null, 1, "2026-12-19T19:23:00Z"),
  ])

  expect(rows).toMatchObject([{ verb: "added a recipe", users: [] }])
})

test("a photo that's the recipe's primary image isn't repeated", () => {
  const primaryImage = { id: 0, url: "", backgroundUrl: null }
  const withPrimaryImage = (e: ActivityEvent): ActivityEvent => ({
    ...e,
    recipe: { ...e.recipe, primaryImage },
  })
  const rows = buildActivityRows(
    [
      event("commented", SAM, 4, "2026-12-19T19:23:00Z", {
        text: "",
        photos: 1,
      }),
      event("created", SAM, 4, "2026-12-19T19:21:00Z"),
      event("commented", SAM, 3, "2026-12-18T19:23:00Z", {
        text: "",
        photos: 1,
      }),
      event("commented", SAM, 2, "2026-12-17T19:23:00Z", {
        text: "Yum",
        photos: 1,
      }),
      event("commented", SAM, 1, "2026-12-16T19:23:00Z", {
        text: "",
        photos: 2,
      }),
    ].map(withPrimaryImage),
  )

  expect(rows).toMatchObject([
    { verb: "added a recipe", comments: [] },
    { verb: "added a photo", comments: [] },
    { verb: "commented", comments: [{ text: "Yum", attachments: [] }] },
    { verb: "added photos", comments: [{ attachments: [{ id: 1 }] }] },
  ])
})

test("comment rows link to the latest comment, other rows to the recipe", () => {
  const rows = buildActivityRows([
    event("commented", SAM, 2, "2026-12-19T19:25:00Z", { text: "Yum" }),
    event("commented", SAM, 2, "2026-12-19T19:23:00Z", { text: "Yum" }),
    event("commented", SAM, 1, "2026-12-18T19:23:00Z", { text: "Yum" }),
    event("created", SAM, 1, "2026-12-18T19:21:00Z"),
  ])
  const [commented, created] = rows

  expect(commented).toMatchObject({ verb: "commented" })
  expect(created).toMatchObject({ verb: "added a recipe", linkedNoteId: null })
  if (commented.type !== "recipe") {
    throw new Error("expected a recipe row")
  }
  expect(commented.linkedNoteId).not.toBeNull()
  expect(commented.linkedNoteId).toBe(commented.comments.at(-1)?.id)
})

test("rows from the same day share a heading, newest day first", () => {
  const days = groupRowsByDay(
    buildActivityRows([
      event("commented", SAM, 3, "2026-12-25T18:00:00Z", { text: "Yum" }),
      event("commented", SAM, 2, "2026-12-25T17:00:00Z", { text: "Yum" }),
      event("created", MAYA, 1, "2026-12-19T18:00:00Z"),
    ]),
  )

  expect(days).toMatchObject([
    {
      date: "2026-12-25",
      rows: [{ recipe: { id: 3 } }, { recipe: { id: 2 } }],
    },
    { date: "2026-12-19", rows: [{ recipe: { id: 1 } }] },
  ])
})

test("a recipe whose only comment is its primary image still merges", () => {
  const primaryImage = { id: 0, url: "", backgroundUrl: null }
  const photo = event("commented", MAYA, 1, "2026-12-19T19:23:00Z", {
    text: "",
    photos: 1,
  })
  const rows = buildActivityRows([
    event("created", MAYA, 2, "2026-12-19T19:51:00Z"),
    { ...photo, recipe: { ...photo.recipe, primaryImage } },
    event("created", MAYA, 1, "2026-12-19T19:21:00Z"),
  ])

  expect(rows).toMatchObject([
    {
      type: "added",
      verb: "added two recipes",
      users: [MAYA],
      recipes: [{ id: 2 }, { id: 1 }],
    },
  ])
})
