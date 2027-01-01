import * as stylex from "@stylexjs/stylex"
import { DialogTrigger } from "react-aria-components"

import { Button } from "@/components/Buttons"
import { Modal } from "@/components/Modal"
import { RotatingLoader } from "@/components/RoatingLoader"
import { FilePreview } from "@/pages/recipe-detail/FilePreview"
import { colors, fontSizes, lineHeights, palette } from "@/tokens.stylex"

const styles = stylex.create({
  button: {
    position: "absolute",
    right: 0,
    top: "-4px",
    zIndex: 10,
    aspectRatio: "1",
    cursor: "pointer",
    borderRadius: "100%",
    borderWidth: 0,
    backgroundColor: palette.uploadBackground,
    padding: "0.3rem",
    fontWeight: 700,
    lineHeight: 0,
    color: palette.uploadText,
  },
  dialogContent: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  dialogActions: {
    display: "flex",
    gap: "0.5rem",
  },
  link: {
    position: "relative",
  },
  progressOverlay: {
    position: "absolute",
    inset: 0,
    zIndex: 10,
    display: "flex",
    width: "100px",
    alignItems: "flex-end",
    justifyContent: "center",
  },
  progress: {
    height: "0.2rem",
    borderRadius: 0,
    accentColor: colors.primary,
  },
  failedOverlay: {
    position: "absolute",
    inset: 0,
    display: "flex",
  },
  failedIcon: {
    margin: "auto",
    fontSize: "2rem",
  },
  files: {
    display: "flex",
    flexWrap: "wrap",
    gap: "0.25rem",
    borderWidth: "thin",
    borderTopStyle: "none",
    borderRightStyle: "solid",
    borderBottomStyle: "solid",
    borderLeftStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    padding: "0.5rem",
  },
  label: {
    marginBottom: "0.5rem",
    cursor: "pointer",
    borderBottomRightRadius: "3px",
    borderBottomLeftRadius: "3px",
    borderWidth: "thin",
    borderTopStyle: "none",
    borderRightStyle: "solid",
    borderBottomStyle: "solid",
    borderLeftStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCard,
    paddingInline: "0.5rem",
    paddingBlock: "0.25rem",
    fontSize: fontSizes.sm,
    lineHeight: lineHeights.sm,
    fontWeight: 500,
    color: colors.textMuted,
  },
  input: {
    display: "none",
  },
})

export type FileUpload = {
  localId: string | undefined
  url: string
  progress?: number
  contentType: string
  state: "loading" | "failed" | "success"
}

function DeleteFileButton({
  removeFile,
  fileId,
}: {
  fileId: string | undefined
  removeFile: (fileId: string | undefined) => void
}) {
  return (
    <DialogTrigger>
      <Button xstyle={styles.button} variant="nostyle">
        &times;
      </Button>
      <Modal title="Delete File">
        <div {...stylex.props(styles.dialogContent)}>
          <div>Are you sure you want to delete this file?</div>
          <div {...stylex.props(styles.dialogActions)}>
            <Button>Cancel</Button>
            <Button
              variant="danger"
              onClick={() => {
                removeFile(fileId)
              }}
            >
              Delete File
            </Button>
          </div>
        </div>
      </Modal>
    </DialogTrigger>
  )
}
function FileWithStatus({
  url,
  contentType,
  backgroundUrl,
  state,
  progress,
}: {
  url: string
  contentType: string
  backgroundUrl: string | null
  state: FileUpload["state"]
  progress?: number
}) {
  return (
    <>
      <a
        href={url}
        target="_blank"
        rel="noreferrer"
        {...stylex.props(styles.link)}
        onClick={(e) => {
          e.stopPropagation()
        }}
      >
        <FilePreview
          contentType={contentType}
          isLoading={state === "loading"}
          src={url}
          backgroundUrl={backgroundUrl}
        />
        {progress != null &&
          // hide the progress bar once it is complete
          progress !== 100 && (
            <div {...stylex.props(styles.progressOverlay)}>
              <progress
                value={progress}
                max="100"
                {...stylex.props(styles.progress)}
              />
            </div>
          )}
      </a>
      {state === "failed" && (
        <div
          {...stylex.props(styles.failedOverlay)}
          title="Image upload failed"
        >
          <div {...stylex.props(styles.failedIcon)}>❌</div>
        </div>
      )}
      {state === "loading" && (
        <div {...stylex.props(styles.failedOverlay)} title="Image uploading...">
          <RotatingLoader />
        </div>
      )}
    </>
  )
}

export function FileUploader({
  addFiles,
  removeFile,
  files,
}: {
  addFiles: (files: FileList) => Promise<void>
  removeFile: (fileId: string | undefined) => void
  files: FileUpload[]
}) {
  return (
    <>
      {files.length > 0 && (
        <div {...stylex.props(styles.files)}>
          {files.map((f) => (
            // NOTE(sbdchd): it's important that the `localId` is consistent
            // throughout the upload content, otherwise we'll wipe out the DOM
            // node and there will be a flash as the image changes.
            <div key={f.localId} {...stylex.props(styles.link)}>
              <FileWithStatus
                progress={f.progress}
                url={f.url}
                contentType={f.contentType}
                state={f.state}
                backgroundUrl={null}
              />
              <DeleteFileButton fileId={f.localId} removeFile={removeFile} />
            </div>
          ))}
        </div>
      )}
      <label {...stylex.props(styles.label)}>
        {/* oxlint-disable-next-line react/forbid-elements */}
        <input
          type="file"
          multiple
          accept="image/jpeg, image/png, application/pdf"
          {...stylex.props(styles.input)}
          onChange={(e) => {
            const newFiles = e.target.files
            if (newFiles != null) {
              void addFiles(newFiles)
              // we want to clear the file input so we can repeatedly upload the
              // same file.
              //
              // @ts-expect-error types don't allow this, but it works
              e.target.value = null
            }
          }}
        />
        Paste, drop, or click to add files
      </label>
    </>
  )
}
