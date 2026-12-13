// QuickJS guest. All measurements are millimetres. This module has no file access.
const dimensions = [
  ["width", "Width", 70, 180, 10],
  ["depth", "Depth", 70, 180, 10],
  ["thickness", "Thickness", 4, 20, 2],
]
const colors = { Cobalt: "#4b80ed", Silver: "#bdcee3", Graphite: "#52617a" }

const edits = new Map()
for (const [field, , min, max, step] of dimensions) {
  for (const [direction, delta] of [["increase", step], ["decrease", -step]]) {
    edits.set(direction + "_" + field, plate => {
      const next = plate[field] + delta
      return next >= min && next <= max ? { ...plate, [field]: next } : null
    })
  }
}
for (const finish of Object.keys(colors)) {
  edits.set("finish_" + finish.toLowerCase(), plate => ({ ...plate, finish }))
}
edits.set("compact", plate => ({ ...plate, width: 90, depth: 70, thickness: 6 }))
edits.set("wide", plate => ({ ...plate, width: 160, depth: 90, thickness: 12 }))

let view
plugin.root = {
  describe() {
    return { api: 1, title: "Properties", operations: [...edits.keys()] }
  },

  edit({ plate, operation }) {
    return edits.get(operation)?.(plate) ?? null
  },

  mount({ surface, plate }) {
    view = plugin.openView(surface)
    this.changed({ plate })
  },

  changed({ plate }) {
    const area = plate.width * plate.depth -
      Math.PI * ((plate.bore ? 17 ** 2 : 0) + (plate.mounts ? 4 * 4.5 ** 2 : 0))
    const volume = area * plate.thickness / 1000
    view.render(div({ size_full: true, flex: true, flex_col: true, p: 20, gap: 18,
      bg: "#ffffff", text_size: 14, text_color: "#243653" },
      column(10,
        caption("Size in millimetres"),
        ...dimensions.map(([field, label, min, max]) =>
          row(6, text(label, { w: 105 }),
            button("−", "decrease_" + field, 32, false, plate[field] <= min),
            div({ w: 50, flex: true, justify_center: true }, text(plate[field])),
            button("+", "increase_" + field, 32, false, plate[field] >= max))),
      ),
      row(8, button("Compact", "compact", 116), button("Wide", "wide", 116)),
      column(10, caption("Finish"),
        row(8, ...Object.entries(colors).map(([name, color]) =>
          button(name, "finish_" + name.toLowerCase(), 78, plate.finish === name, false, color)))),
      div({ bg: "#f1f5fb", rounded: 8, p: 14, flex: true, flex_col: true, gap: 4 },
        caption("Solid volume"),
        text(volume.toFixed(1) + " cm³", { text_size: 23, text_color: "#203652" })),
    ))
  },
}

function row(gap, ...children) {
  return div({ flex: true, items_center: true, gap }, ...children)
}

function column(gap, ...children) {
  return div({ flex: true, flex_col: true, gap }, ...children)
}

function caption(label) {
  return text(label, { text_size: 13, text_color: "#536985" })
}

function button(label, operation, w, selected = false, disabled = false, color) {
  return div({
    w, h: color ? 58 : 32, flex: true, flex_col: true, gap: 5, justify_center: true, items_center: true,
    rounded: 6, border: 1,
    bg: selected ? "#e4eeff" : "#ffffff",
    border_color: selected ? "#83a9f5" : "#d7dfea",
    text_color: disabled ? "#b3bfce" : selected ? "#2858c6" : "#263855",
    text_size: color ? 12 : 14,
    on_click: disabled ? undefined : () => host.invoke({ operation }),
  },
    color && div({ bg: color, rounded: 8, w: 24, h: 13 }),
    text(label))
}
