import * as stylex from "@stylexjs/stylex"
import React, { useState } from "react"
import { useHistory } from "react-router"

import { Button } from "@/components/Buttons"
import { NavPage } from "@/components/Page"
import { TextInput } from "@/components/TextInput"
import { errorMessage } from "@/http"
import { useRecipeCreate } from "@/queries/useRecipeCreate"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"
import { recipeURL } from "@/urls"

const styles = stylex.create({
  fieldLabel: {
    textAlign: "left",
    fontSize: "14px",
    fontWeight: 500,
  },
  fields: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  error: {
    marginBottom: "0.25rem",
    textAlign: "left",
    color: colors.danger,
  },
  page: {
    marginInline: "auto",
    maxWidth: "500px",
    flexDirection: "column",
    textAlign: "center",
  },
  title: {
    marginBlock: "0.5rem",
    textAlign: "left",
    fontSize: fontSizes.lg,
    lineHeight: lineHeights.lg,
    fontWeight: 500,
  },
  formDivider: {
    marginTop: "0.5rem",
    textAlign: "center",
  },
})

function CreateFromURLForm() {
  const [url, setUrl] = useState("")
  const history = useHistory()
  const recipeCreate = useRecipeCreate()

  const handleImport = (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault()
    recipeCreate.mutate(
      {
        from_url: url,
      },
      {
        onSuccess: (res) => {
          history.push(recipeURL(res.id, res.name))
        },
      },
    )
  }
  return (
    <form onSubmit={handleImport}>
      <div {...stylex.props(styles.fieldLabel)}>URL</div>
      <div {...stylex.props(styles.fields)}>
        <TextInput
          placeholder="https://cooking.nytimes.com..."
          name="recipe url"
          value={url}
          onChange={(e) => {
            setUrl(e.target.value)
          }}
        />

        <Button
          variant="primary"
          type="submit"
          loading={recipeCreate.isPending}
        >
          {recipeCreate.isPending ? "Importing..." : "Import"}
        </Button>
      </div>
      {recipeCreate.isError ? (
        <div {...stylex.props(styles.error)}>
          Error: {errorMessage(recipeCreate.error) ?? "something went wrong."}
        </div>
      ) : null}
    </form>
  )
}

function CreateManuallyForm() {
  const [title, setTitle] = useState("")
  const recipeCreate = useRecipeCreate()
  const history = useHistory()

  const handleManualAdd = (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault()
    recipeCreate.mutate(
      {
        name: title,
      },
      {
        onSuccess: (res) => {
          history.push({
            pathname: recipeURL(res.id, res.name),
            search: "edit=1",
          })
        },
      },
    )
  }
  return (
    <form onSubmit={handleManualAdd}>
      <div {...stylex.props(styles.fieldLabel)}>Title</div>
      <div {...stylex.props(styles.fields)}>
        <TextInput
          placeholder="Butternutt Squash Soup"
          name="recipe url"
          value={title}
          onChange={(e) => {
            setTitle(e.target.value)
          }}
        />
        {recipeCreate.isError ? (
          <div {...stylex.props(styles.error)}>
            Error:
            {errorMessage(recipeCreate.error) ??
              (recipeCreate.error instanceof Error
                ? recipeCreate.error.message
                : "something went wrong.")}
          </div>
        ) : null}
        <Button type="submit" loading={recipeCreate.isPending}>
          Add Manually
        </Button>
      </div>
    </form>
  )
}

export function RecipeCreatePage() {
  return (
    <NavPage title="Add Recipe">
      <div {...stylex.props(styles.page)}>
        <h1 {...stylex.props(styles.title)}>Add Recipe</h1>
        <CreateFromURLForm />
        <div {...stylex.props(styles.formDivider)}>or</div>
        <CreateManuallyForm />
      </div>
    </NavPage>
  )
}
