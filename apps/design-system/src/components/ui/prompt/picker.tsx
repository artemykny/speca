"use client"

import { useLayoutEffect, useRef, useState } from "react"
import { Slider } from "@base-ui/react/slider"
import { Toolbar } from "@base-ui/react/toolbar"
import {
  ArrowCounterClockwiseIcon,
  CaretDownIcon,
  CaretLeftIcon,
  CaretRightIcon,
  CheckIcon,
  LightningIcon,
} from "@phosphor-icons/react"
import { cn } from "cn"

import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"

const promptModels = ["GPT-6.3 Astra", "GPT-5.4 mini", "GPT-5.3-Codex"]
const promptEfforts = ["Low", "Medium", "High", "Ultra"]

type PromptPickerProps = {
  model: string
  models?: readonly string[]
  onModelChange: (model: string) => void
  effort: string
  efforts?: readonly string[]
  onEffortChange: (effort: string) => void
  disabled?: boolean
}

const iconButton =
  "grid size-6 place-items-center rounded-full hover:bg-accent focus-visible:outline-2 focus-visible:outline-foreground"
const modelRow =
  "flex h-8 w-full items-center gap-2 rounded-lg px-2 text-sm outline-none hover:bg-accent focus-visible:bg-accent"

function PromptPicker({
  model,
  models = promptModels,
  onModelChange,
  effort,
  efforts = promptEfforts,
  onEffortChange,
  disabled,
}: PromptPickerProps) {
  const [choosingModel, setChoosingModel] = useState(false)
  const popup = useRef<HTMLDivElement>(null)
  const slider = useRef<HTMLInputElement>(null)
  const chooseModel = useRef<HTMLButtonElement>(null)
  const selectedModel = useRef<HTMLButtonElement>(null)
  const selectedIndex = Math.max(0, models.indexOf(model))

  function showModels(show: boolean) {
    // Keep focus inside the popover while the current button unmounts.
    popup.current?.focus({ preventScroll: true })
    setChoosingModel(show)
  }

  useLayoutEffect(() => {
    const target = choosingModel ? selectedModel : chooseModel
    // Toolbar registers its buttons during layout, before it can move focus.
    queueMicrotask(() => target.current?.focus({ preventScroll: true }))
  }, [choosingModel])

  function selectEffort(index: number) {
    const next = efforts[index]
    if (next !== undefined && next !== effort) onEffortChange(next)
  }

  return (
    <Popover
      key={String(disabled)}
      onOpenChange={(open, details) => {
        if (!open && choosingModel && details.reason === "escape-key") {
          details.cancel()
          showModels(false)
        }
      }}
      onOpenChangeComplete={(open) => {
        if (!open) setChoosingModel(false)
        else if (!popup.current?.matches(":focus-within")) {
          slider.current?.focus({ preventScroll: true })
        }
      }}
    >
      <PopoverTrigger
        type="button"
        disabled={disabled}
        aria-label="Model and reasoning effort"
        aria-description={`${model}, ${effort}`}
        className="flex h-7 items-center gap-1.5 rounded-full px-2.5 text-[13px]/4 font-medium whitespace-nowrap text-foreground hover:bg-accent focus-visible:outline-2 focus-visible:outline-foreground disabled:pointer-events-none disabled:opacity-50 data-popup-open:bg-accent"
      >
        <span className="truncate">{model}</span>
        <span className="text-muted-foreground">{effort}</span>
        <CaretDownIcon className="size-4 text-muted-foreground" />
      </PopoverTrigger>
      <PopoverContent
        ref={popup}
        side="top"
        align="start"
        sideOffset={4}
        initialFocus={efforts.length < 2 ? chooseModel : slider}
        aria-label="Model and reasoning effort"
        className={cn(
          "w-[254px] max-w-[calc(100vw-10px)] rounded-[16px]",
          choosingModel ? "gap-0 p-1" : "h-[94px] gap-3 px-3 pt-2 pb-3"
        )}
      >
        {choosingModel ? (
          <>
            <button
              type="button"
              aria-label="Back"
              className={cn(modelRow, "font-medium")}
              onClick={() => showModels(false)}
            >
              <CaretLeftIcon className="size-4 text-muted-foreground" />
              Model
            </button>
            <Toolbar.Root orientation="vertical" aria-label="Model">
              {models.map((item, index) => (
                <Toolbar.Button
                  type="button"
                  key={item}
                  ref={index === selectedIndex ? selectedModel : undefined}
                  aria-pressed={model === item}
                  className={cn(modelRow, "justify-between")}
                  onClick={() => {
                    if (item !== model) onModelChange(item)
                    showModels(false)
                  }}
                >
                  <span className="truncate">{item}</span>
                  {model === item && <CheckIcon className="size-4 shrink-0" />}
                </Toolbar.Button>
              ))}
            </Toolbar.Root>
          </>
        ) : (
          <>
            <div className="flex items-start justify-between">
              <button
                type="button"
                aria-label="Use lowest effort"
                className={iconButton}
                onClick={() => selectEffort(0)}
              >
                <LightningIcon weight="fill" className="size-4" />
              </button>
              <button
                ref={chooseModel}
                type="button"
                aria-label="Choose model"
                aria-description={model}
                className="flex h-[37px] w-[116px] flex-col items-center justify-center rounded-[6px] bg-muted hover:bg-accent focus-visible:outline-2 focus-visible:outline-foreground"
                onClick={() => showModels(true)}
              >
                <span className="text-sm/4.5 font-medium">{effort}</span>
                <span className="flex w-full items-center justify-center gap-0.5 px-1 text-[11px]/3.5 text-muted-foreground">
                  <span className="truncate">{model}</span>
                  <CaretRightIcon className="size-3 shrink-0" />
                </span>
              </button>
              <button
                type="button"
                aria-label="Reset model and effort"
                className={cn(iconButton, "text-muted-foreground")}
                onClick={() => {
                  if (models.length && models[0] !== model) onModelChange(models[0])
                  selectEffort(efforts.length > 1 ? 1 : 0)
                }}
              >
                <ArrowCounterClockwiseIcon className="size-4" />
              </button>
            </div>
            <Slider.Root
              min={0}
              max={Math.max(1, efforts.length - 1)}
              disabled={efforts.length < 2}
              value={Math.max(0, efforts.indexOf(effort))}
              onValueChange={selectEffort}
              thumbAlignment="edge"
            >
              <Slider.Control className="relative flex h-6 w-full touch-none items-center select-none">
                <Slider.Track className="h-full w-full overflow-hidden rounded-full bg-border">
                  <Slider.Indicator className="bg-linear-to-r from-foreground to-muted-foreground" />
                </Slider.Track>
                <Slider.Thumb
                  inputRef={slider}
                  aria-label="Reasoning effort"
                  aria-valuetext={effort}
                  className="block size-7 rounded-full bg-white shadow-md ring-1 ring-black/10 has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-foreground/50"
                />
              </Slider.Control>
            </Slider.Root>
          </>
        )}
      </PopoverContent>
    </Popover>
  )
}

export { PromptPicker, promptModels, promptEfforts, type PromptPickerProps }
