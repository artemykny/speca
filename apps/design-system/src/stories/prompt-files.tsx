import { useState } from "react"
import { FileTextIcon, XIcon } from "@phosphor-icons/react"
import {
  Attachment as AttachmentCard,
  AttachmentAction,
  AttachmentActions,
  AttachmentContent,
  AttachmentDescription,
  AttachmentGroup,
  AttachmentMedia,
  AttachmentTitle,
} from "../components/ui/attachment"
import type { Attachment } from "./agentic-chat/model"

export function usePromptFiles() {
  const [files, setFiles] = useState<Attachment[]>([])

  function attach(selected: File[]) {
    const additions = selected.map((file, index) => ({
      id: `${Date.now()}-${index}-${file.name}`,
      name: file.name,
      size: file.size,
    }))
    setFiles((previous) => [...previous, ...additions])
  }

  function remove(id: string) {
    setFiles((previous) => previous.filter((file) => file.id !== id))
  }

  return { files, setFiles, attach, remove }
}

export function FileChips({
  files,
  onRemove,
  onOpen,
  disabled,
}: {
  files: Attachment[]
  onRemove?: (id: string) => void
  onOpen?: (file: Attachment) => void
  disabled?: boolean
}) {
  return (
    <AttachmentGroup className="flex-wrap overflow-visible">
      {files.map((file) => (
        <AttachmentCard key={file.id} size="sm">
          <AttachmentMedia>
            <FileTextIcon aria-hidden="true" />
          </AttachmentMedia>
          <AttachmentContent>
            <button
              type="button"
              disabled={disabled || !onOpen}
              onClick={() => onOpen?.(file)}
              className="max-w-40 rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <AttachmentTitle>{file.name}</AttachmentTitle>
              <AttachmentDescription>
                {Math.max(1, Math.round(file.size / 1024))} KB
              </AttachmentDescription>
            </button>
          </AttachmentContent>
          {onRemove && (
            <AttachmentActions>
              <AttachmentAction
                aria-label={`Remove ${file.name}`}
                disabled={disabled}
                onClick={() => onRemove(file.id)}
              >
                <XIcon />
              </AttachmentAction>
            </AttachmentActions>
          )}
        </AttachmentCard>
      ))}
    </AttachmentGroup>
  )
}
