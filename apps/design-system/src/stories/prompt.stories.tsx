import { useState } from "react"
import type { Meta, StoryObj } from "@storybook/react-vite"
import { useArgs } from "storybook/preview-api"
import { Prompt, promptModels, type PromptProps } from "../components/ui/prompt"
import { TooltipProvider } from "../components/ui/tooltip"
import { FileChips, usePromptFiles } from "./prompt-files"

type Settings = Pick<PromptProps, "model" | "mode" | "running" | "disabled">
const defaults: Settings = {
  model: promptModels[0],
  mode: "agent",
  running: false,
  disabled: false,
}

function Example({
  update,
  ...settings
}: Settings & { update: (settings: Partial<Settings>) => void }) {
  const [value, setValue] = useState("")
  const { files, setFiles, attach, remove } = usePromptFiles()

  return (
    <TooltipProvider>
      <div className="w-[calc(100vw-2rem)] max-w-[704px] space-y-3">
        {!!files.length && (
          <FileChips files={files} onRemove={remove} disabled={settings.disabled} />
        )}
        <Prompt
          {...settings}
          value={value}
          onValueChange={setValue}
          onModelChange={(model) => update({ model })}
          onModeChange={(mode) => update({ mode })}
          onAttach={attach}
          onSend={() => {
            setValue("")
            setFiles([])
          }}
          onStop={() => update({ running: false })}
        />
      </div>
    </TooltipProvider>
  )
}

function StandalonePrompt() {
  const [settings, setSettings] = useState(defaults)
  return (
    <Example
      {...settings}
      update={(next) => setSettings((current) => ({ ...current, ...next }))}
    />
  )
}

const meta = {
  title: "AI components/Prompt",
  component: StandalonePrompt,
  args: defaults,
  argTypes: {
    model: { name: "Model", control: "select", options: promptModels },
    mode: {
      name: "Mode",
      control: { type: "inline-radio", labels: { agent: "Agent", ask: "Ask" } },
      options: ["agent", "ask"],
    },
    running: { name: "Running", control: "boolean" },
    disabled: { name: "Disabled", control: "boolean" },
  },
  render: function Render(args) {
    const [, updateArgs] = useArgs<Settings>()
    return <Example {...args} update={updateArgs} />
  },
} satisfies Meta<Settings>

export default meta
export const Default: StoryObj<typeof meta> = {}
