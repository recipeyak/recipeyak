import * as stylex from "@stylexjs/stylex"
import React from "react"

import { CloseButton } from "@/components/CloseButton"
import { Tag } from "@/components/Tag"
import { TextInput } from "@/components/TextInput"

const styles = stylex.create({
  root: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
  },
  textInput: {
    maxWidth: "200px",
  },
})

export function TagEditor({
  tags,
  onChange,
}: {
  readonly tags: readonly string[]
  readonly onChange: (_: string[]) => void
}) {
  const [newTag, setNewTag] = React.useState("")
  function handleNewTag(e: React.KeyboardEvent<HTMLInputElement>) {
    if (e.key !== "Enter") {
      return
    }
    // Prevent the enclosing form from submitting.
    e.preventDefault()
    const tag = newTag.trim()
    if (tag === "" || tags.includes(tag)) {
      return
    }
    onChange([...tags, tag])
    setNewTag("")
  }
  return (
    <div {...stylex.props(styles.root)}>
      {tags?.map((tag) => (
        <Tag fontWeight="normal" key={tag}>
          {tag}{" "}
          <CloseButton
            onClose={() => {
              onChange(tags.filter((x) => x !== tag))
            }}
          />
        </Tag>
      ))}
      <TextInput
        xstyle={styles.textInput}
        placeholder="new tag"
        value={newTag}
        onChange={(e) => {
          setNewTag(e.target.value)
        }}
        onKeyDown={handleNewTag}
      />
    </div>
  )
}
