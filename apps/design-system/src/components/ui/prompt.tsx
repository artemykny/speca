"use client"

import { useId, useRef, type Ref } from "react"
import { Toggle } from "@base-ui/react/toggle"
import { ToggleGroup } from "@base-ui/react/toggle-group"
import { ArrowUpIcon, PaperclipIcon, SquareIcon } from "@phosphor-icons/react"
import { cn } from "cn"

import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupTextarea,
} from "@/components/ui/input-group"
import { Label } from "@/components/ui/label"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"

const promptModels = ["Balanced", "Fast", "Thorough"]
const modes = { agent: "Agent", ask: "Ask" }
type PromptMode = keyof typeof modes

type PromptProps = {
  ref?: Ref<HTMLTextAreaElement>
  className?: string
  value: string
  onValueChange: (value: string) => void
  model: string
  models?: readonly string[]
  onModelChange: (model: string) => void
  mode: PromptMode
  onModeChange: (mode: PromptMode) => void
  running?: boolean
  busy?: boolean
  disabled?: boolean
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
  model,
  models = promptModels,
  onModelChange,
  mode,
  onModeChange,
  running = false,
  busy = running,
  disabled = false,
  placeholder = busy ? "Add a follow-up to the queue…" : "Ask about this workspace…",
  sendLabel = busy ? "Queue message" : "Send message",
  onAttach,
  onSend,
  onStop,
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
            <Select
              value={model}
              disabled={disabled}
              onValueChange={(next) => {
                if (next !== null) onModelChange(next)
              }}
            >
              <SelectTrigger
                aria-label="Model"
                size="sm"
                className="w-[108px] rounded-full border-0 bg-secondary px-2.5 py-0 text-xs font-medium text-foreground hover:bg-accent data-popup-open:bg-accent"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent alignItemWithTrigger={false} align="start" sideOffset={4}>
                {models.map((item) => (
                  <SelectItem key={item} value={item}>
                    {item}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <ToggleGroup
              aria-label="Conversation mode"
              className="flex gap-0 rounded-full bg-secondary p-0.5"
              disabled={disabled}
              value={[mode]}
              onValueChange={([next]) => {
                if (next) onModeChange(next)
              }}
            >
              {Object.entries(modes).map(([key, label]) => (
                <Toggle
                  key={key}
                  value={key}
                  className="h-6 w-[54px] rounded-full text-xs font-medium text-muted-foreground outline-none hover:bg-accent hover:text-foreground focus-visible:outline-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50 aria-pressed:bg-background aria-pressed:text-foreground aria-pressed:ring-1 aria-pressed:ring-foreground/5 dark:aria-pressed:ring-foreground/10"
                >
                  {label}
                </Toggle>
              ))}
            </ToggleGroup>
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

export { Prompt, promptModels, type PromptMode, type PromptProps }
