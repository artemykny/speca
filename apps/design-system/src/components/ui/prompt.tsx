"use client"

import { useId, useRef, type Ref } from "react"
import {
  ArrowUpIcon,
  PaperclipIcon,
  SquareIcon,
} from "@phosphor-icons/react"
import { cn } from "cn"

import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupTextarea,
} from "@/components/ui/input-group"
import { Label } from "@/components/ui/label"
import {
  PromptPicker,
  promptEfforts,
  promptModels,
  type PromptPickerProps,
} from "@/components/ui/prompt/picker"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"

type PromptProps = PromptPickerProps & {
  ref?: Ref<HTMLTextAreaElement>
  className?: string
  value: string
  onValueChange: (value: string) => void
  running?: boolean
  busy?: boolean
  placeholder?: string
  sendLabel?: string
  onAttach: (files: File[]) => void
  onSend: () => void
  onStop: () => void
}

function Prompt({
  ref,
  className,
  value,
  onValueChange,
  running = false,
  busy = running,
  disabled = false,
  placeholder = busy ? "Add a follow-up to the queue…" : "Ask about this workspace…",
  sendLabel = busy ? "Queue message" : "Send message",
  onAttach,
  onSend,
  onStop,
  ...picker
}: PromptProps) {
  const id = useId()
  const fileInput = useRef<HTMLInputElement>(null)
  const canSend = !disabled && !!value.trim()

  return (
    <form
      data-slot="prompt"
      className={cn("w-full", className)}
      onSubmit={(event) => {
        event.preventDefault()
        if (canSend) onSend()
      }}
    >
      <Label htmlFor={id} className="sr-only">
        Message the agent
      </Label>
      <InputGroup className="rounded-3xl border-transparent bg-muted">
        <InputGroupTextarea
          ref={ref}
          id={id}
          value={value}
          onChange={(event) => onValueChange(event.target.value)}
          disabled={disabled}
          placeholder={placeholder}
          className="max-h-36 min-h-20 resize-none px-4 py-3"
          onKeyDown={(event) => {
            if (
              event.key === "Enter" &&
              !event.shiftKey &&
              !event.nativeEvent.isComposing
            ) {
              event.preventDefault()
              event.currentTarget.form?.requestSubmit()
            }
          }}
        />
        <InputGroupAddon
          align="block-end"
          className="flex-wrap justify-between gap-2 px-3 pb-3"
        >
          <div className="flex flex-wrap items-center gap-1">
            <Tooltip>
              <TooltipTrigger
                render={
                  <InputGroupButton
                    size="icon-sm"
                    aria-label="Attach files"
                    disabled={disabled}
                    className="rounded-full hover:bg-accent"
                    onClick={() => fileInput.current?.click()}
                  />
                }
              >
                <PaperclipIcon />
              </TooltipTrigger>
              <TooltipContent>Attach files</TooltipContent>
            </Tooltip>
            <PromptPicker {...picker} disabled={disabled} />
          </div>
          <div className="ml-auto flex items-center gap-2">
            {running && (
              <InputGroupButton
                size="sm"
                variant="outline"
                className="h-8"
                disabled={disabled}
                onClick={onStop}
              >
                <SquareIcon />
                Stop
              </InputGroupButton>
            )}
            <InputGroupButton
              type="submit"
              size="icon-sm"
              variant="default"
              aria-label={sendLabel}
              disabled={!canSend}
            >
              <ArrowUpIcon />
            </InputGroupButton>
          </div>
        </InputGroupAddon>
      </InputGroup>
      <input
        ref={fileInput}
        type="file"
        multiple
        hidden
        disabled={disabled}
        aria-label="Attach local files"
        onChange={(event) => {
          const files = Array.from(event.target.files ?? [])
          if (files.length) onAttach(files)
          event.target.value = ""
        }}
      />
    </form>
  )
}

export { Prompt, promptModels, promptEfforts, type PromptProps }
