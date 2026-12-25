// The dossier of a recipe on paper (CPT-26.21), "page de garde, tout bien séparé", as the page
// "Impression" draws it (`dossier` of docs/design/prune-a/build/print.mjs,
// `dossier-tartelette.pdf`): its data is read as `sys.inputs`, written by `printed_dossier.rs`,
// every word and colour the core's, the colours already greys for a print in black and white. The
// core puts `printed_parts.typ` before it, the parts it shares with the technical sheet. Its pages
// are those of the dossier, larger than the sheet's (`.pr-a`): 14 mm at the top, 15 mm at the sides
// and 10 mm at the bottom, the text at 12pt on lines of 1.45.
//
// The cover: the venue and "Fiche technique", the badge, the category, the name and the batch,
// the facts, the timeline of the method, then "Il faut d'abord" and "Allergènes" side by side.
// Then the mise en place, the method and the allergens, each from a page of its own. A list too
// long for its page continues on the next under "<its heading>, suite"; the type never shrinks and
// a row or a step is never broken: each is measured, and the pages are made from those heights
// before any is drawn, so that each foot says its page among all of them. Each part opens with a
// bookmark of the PDF, which the core reads back to say the pages under the preview.

#let s = (
  text: 12pt, height: 1.45, small: 8.5pt, heading: 16pt,
  row-y: 9 * px, row-gap: 11 * px, tick: 14 * px, badge: 34 * px, quantity: 14pt,
  step-y: 12 * px, step-column: 34 * px, number: 30 * px, number-text: 13pt, step-x: 12 * px, step-gap: 3 * px,
  pill: 26 * px, pill-radius: 13 * px, pill-left: 8 * px, pill-right: 11 * px, pill-text: 0.84 * 12pt, pill-y: 0pt,
  foot: 8.5pt, notes-line: 34 * px,
)
#let white = rgb(data.colours.white)
#let oven = rgb(data.colours.oven)
#let rest = rgb(data.colours.rest)
#let top = 14mm
#let side = 15mm
#let bottom = 10mm
#let room = 210mm - 2 * side
#let high = 297mm - top - bottom
// The name of the cover, tracked as the poster's (G-26.10-4) so that a name the mockup holds on
// one line holds on one line.
#let cover-tracking = -0.035em
// The least room "Notes" takes, and its margin above.
#let least-notes = 25mm
#let above-notes = 8mm

#set document(title: data.title)
#set page(paper: "a4", margin: (top: top, x: side, bottom: bottom))
#set text(font: "Inter", size: 12pt, fill: ink, lang: "fr", hyphenate: false, top-edge: "ascender", bottom-edge: "descender")
#set par(leading: (1.45 - inter) * 1em, spacing: 0pt, justify: false)
#set block(spacing: 0pt)
#show heading: none

// The bookmark a part opens with, which draws nothing.
#let bookmark(title) = place(heading(outlined: false, bookmarked: true, title))

// The kicker that opens a page of a part.
#let page-kicker(words) = kicker(words, height: s.height)

// The fills of the timeline, each kind its sign beside its colour: the work dark, the appliance
// striped across, the rest dotted.
#let stripes = tiling(size: (7 * px * calc.sqrt(2), 7 * px * calc.sqrt(2)), {
  let side = 7 * px * calc.sqrt(2)
  let band = 4 * px * calc.sqrt(2)
  place(rect(width: side, height: side, fill: white))
  place(polygon(fill: oven, (0pt, 0pt), (band, 0pt), (0pt, band)))
  place(polygon(fill: oven, (side, 0pt), (side, band), (band, side), (0pt, side)))
})
#let dots = tiling(size: (6 * px, 6 * px), {
  place(rect(width: 6 * px, height: 6 * px, fill: white))
  place(dx: 3 * px - 1.3 * px, dy: 3 * px - 1.3 * px, circle(radius: 1.3 * px, fill: rest))
})
#let fill-of(kind) = if kind == "work" { frame } else if kind == "appliance" { stripes } else { dots }

// The timeline: one segment a run of steps of one kind, as wide as the square root of its minutes
// in the width of the bar inside its border, a rule between two; its numbers in the middle.
#let timeline(t) = {
  let border = 1.2 * px
  let inner = room - 2 * border
  let height = 22 * px - 2 * border
  let roots = t.runs.map(r => calc.sqrt(r.minutes))
  let sum = roots.sum()
  let free = inner - (t.runs.len() - 1) * border
  let cells = ()
  for (at, r) in t.runs.enumerate() {
    if at > 0 { cells.push(box(width: border, height: height, fill: frame)) }
    cells.push(box(width: free * roots.at(at) / sum, height: height, fill: fill-of(r.kind), clip: true,
      align(center + horizon, text(font: titles, weight: "extrabold", size: 8.5pt, top-edge: "cap-height", bottom-edge: "baseline", fill: if r.kind == "work" { white } else { ink }, r.label))))
  }
  page-kicker(t.title)
  v(6 * px)
  ringed(border, box(width: room - border, height: 22 * px - border, radius: 4 * px, stroke: border + frame, clip: true, inset: border / 2,
    stack(dir: ltr, ..cells)))
  v(7 * px)
  let swatch(kind) = box(baseline: 1 * px, ringed(1 * px, box(width: 16 * px - 1 * px, height: 10 * px - 1 * px, radius: 2 * px, stroke: 1 * px + frame, fill: fill-of(kind))))
  lines(9.5pt, s.height, fill: muted, stack(dir: ltr, spacing: 16 * px,
    ..t.legend.map(l => { swatch(l.kind); h(5 * px); l.label }),
    t.note,
  ))
}

// The facts of the cover, four a line: each its icon and what it is, then its value large.
#let facts(list) = {
  let columns = 4
  let cell(f, first) = block(width: 100%, height: 100%,
    inset: (top: 10 * px, bottom: 12 * px, right: 12 * px, left: if first { 0pt } else { 12 * px + 1 * px }),
    stroke: if first { none } else { (left: 1 * px + line-ink) },
    {
      lines(9.5pt, s.height, fill: muted, stack(dir: ltr, spacing: 5 * px, box(height: 9.5pt * s.height, align(horizon, icon(f.icon, 13 * px))), box(height: 9.5pt * s.height, align(horizon, f.label))))
      v(4 * px)
      display(f.value, 20pt, 1.05, tracking: -0.01em)
    })
  let rows = range(calc.ceil(list.len() / columns)).map(at => list.slice(at * columns, calc.min(list.len(), (at + 1) * columns)))
  block(width: 100%, stroke: (top: 2 * px + frame, bottom: 1 * px + rule), inset: (top: 2 * px, bottom: 1 * px),
    stack(..rows.map(r => grid(columns: (1fr,) * columns, rows: auto, ..r.enumerate().map(((at, f)) => cell(f, at == 0))))))
}

// The cover's "Il faut d'abord": the bases with "sa fiche à part", no box to tick; as many as
// `space` holds, the others said in a line under them.
#let first-bases(f, width, space) = {
  let shown(count) = {
    titled(f.title, f.meta, s)
    v(below-heading)
    let rows = f.rows.slice(0, count)
    for (at, r) in rows.enumerate() {
      row(r, at == rows.len() - 1 and count == f.rows.len(), s, tick: false, badge-size: 28 * px)
    }
    if count < f.rows.len() {
      lines(s.small, s.height, fill: muted, f.others.at(f.rows.len() - count - 1))
    }
  }
  let count = f.rows.len()
  while count > 0 and measure(shown(count), width: width).height > space { count -= 1 }
  shown(count)
}

// The cover, laid out above its foot.
#let cover(foot-high) = {
  bookmark(data.bookmarks.cover)
  grid(columns: (1fr, auto), align: bottom, page-kicker(data.venue), page-kicker(data.paper))
  v(18mm)
  badge(data.badge, 112 * px)
  if data.category != none {
    v(10 * px + 8 * px)
    page-kicker(data.category)
  }
  v(10 * px + 10 * px)
  display(data.name, 40pt, 1, tracking: cover-tracking)
  v(10 * px)
  lines(15pt, s.height, data.batch, fill: muted)
  if data.facts.len() > 0 {
    v(12mm)
    facts(data.facts)
  }
  if data.timeline != none {
    v(10mm)
    timeline(data.timeline)
  }
  let columns = ()
  let half = (room - 10mm) / 2
  if data.first != none { columns.push("first") }
  if data.allergens != none { columns.push("allergens") }
  if columns.len() > 0 {
    v(10mm)
    layout(size => {
      let space = size.height - foot-high
      grid(columns: (half, half), column-gutter: 10mm, ..columns.map(c => if c == "first" {
        first-bases(data.first, half, space)
      } else {
        titled(data.allergens.title, data.allergens.meta, s)
        v(below-heading)
        allergen-pills(data.allergens, half, s)
      }))
    })
  }
}

// A cell of the allergens' page: the mark, the name and what brings it, then "Contient", or
// "Peut contenir" with the mark dashed for a trace; `height` high, ruled below.
#let allergen-cell(c, height) = block(width: 100%, height: height, inset: (y: 9 * px), stroke: (bottom: 1 * px + line-ink), grid(
  columns: (40 * px, 1fr, auto),
  column-gutter: 12 * px,
  align: horizon,
  ringed(1.5 * px, box(width: inside(40 * px, 1.5 * px), height: inside(40 * px, 1.5 * px), radius: 11 * px,
    fill: if c.trace { white } else { frame },
    stroke: if c.trace { (paint: frame, thickness: 1.5 * px, dash: "dashed") } else { 1.5 * px + frame },
    align(center + horizon, icon(c.icon, 22 * px)))),
  {
    lines(12pt, s.height, c.name, weight: "bold")
    lines(0.8 * 12pt, s.height, c.brought, fill: muted)
  },
  lines(0.85 * 12pt, s.height, upper(c.state), weight: "extrabold", tracking: 0.04em),
))

// The allergens' page: "Allergènes" and its count, what the recipe contains two a line, then its
// traces, and where they are drawn from.
#let allergens-page() = {
  let a = data.allergens
  bookmark(data.bookmarks.allergens)
  page-kicker(a.kicker)
  v(6mm)
  titled(a.title, a.meta, s)
  v(6 * px)
  let half = (room - 10mm) / 2
  let pairs = range(calc.ceil(a.cells.len() / 2)).map(at => a.cells.slice(at * 2, calc.min(a.cells.len(), at * 2 + 2)))
  for pair in pairs {
    let height = calc.max(..pair.map(c => measure(allergen-cell(c, auto), width: half).height))
    grid(columns: (half, half), column-gutter: 10mm, ..pair.map(c => allergen-cell(c, height)))
  }
  v(8mm)
  lines(10pt, s.height, a.note, fill: muted)
}

// The units of a part that flows: each list's heading with its first row, then each next row;
// the heading again, "<its heading>, suite", over the first row of a list on a next page.
#let flow-units(sections) = {
  let units = ()
  for (at, part) in sections.enumerate() {
    for (k, body) in part.rows.enumerate() {
      units.push((
        section: at,
        before: if k == 0 and units.len() > 0 { 9mm } else { 0pt },
        first: k == 0,
        body: body,
      ))
    }
  }
  units
}

// A unit as a page draws it: with its heading when it opens its list or its page.
#let drawn-unit(sections, u, opens) = {
  let part = sections.at(u.section)
  if u.first {
    titled(part.title, part.meta, s)
    v(below-heading)
  } else if opens {
    titled(part.title + data.suite, "", s)
    v(below-heading)
  }
  u.body
}

// The pages of a part that flows, from the units: where each starts and ends, and the room left
// under the last.
#let flow-pages(sections, units, space) = {
  let pages = ()
  let from = 0
  while from < units.len() {
    let at = from
    let used = 0pt
    while at < units.len() {
      let u = units.at(at)
      let h = measure(drawn-unit(sections, u, at == from), width: room).height + if at > from { u.before } else { 0pt }
      if at > from and used + h > space { break }
      used += h
      at += 1
    }
    pages.push((from: from, to: at, left: space - used))
    from = at
  }
  pages
}

// A page of a part that flows: its kicker, its units, "Notes" on its last page when there is room.
#let flow-page(part, sections, units, p, last) = {
  page-kicker(part.kicker)
  v(6mm)
  for at in range(p.from, p.to) {
    let u = units.at(at)
    if at > p.from { v(u.before) }
    drawn-unit(sections, u, at == p.from)
  }
  if last and p.left - above-notes >= least-notes {
    v(above-notes)
    notes(p.left - above-notes, s)
  }
}

#context {
  let foot-high = measure(foot(1, 1, s), width: room).height
  let space = high - measure(page-kicker("A"), width: room).height - 6mm - foot-high
  // The parts that flow: the mise en place, its rows; the method, its steps.
  let flows = ()
  if data.prep != none {
    let sections = data.prep.sections.map(part => (title: part.title, meta: part.meta, rows: part.rows.enumerate().map(((at, r)) => row(r, at == part.rows.len() - 1, s))))
    flows.push((part: data.prep, mark: data.bookmarks.prep, sections: sections))
  }
  if data.method != none {
    let m = data.method
    let sections = ((title: m.title, meta: m.meta, rows: m.steps.enumerate().map(((at, st)) => step(st, at == m.steps.len() - 1, s))),)
    flows.push((part: m, mark: data.bookmarks.method, sections: sections))
  }
  let planned = flows.map(f => {
    let units = flow-units(f.sections)
    (flow: f, units: units, pages: flow-pages(f.sections, units, space))
  })
  let total = 1 + planned.map(p => p.pages.len()).sum(default: 0) + if data.allergens != none { 1 } else { 0 }
  let page = 1
  block(height: high - foot-high, cover(foot-high))
  foot(page, total, s)
  for plan in planned {
    for (at, p) in plan.pages.enumerate() {
      pagebreak()
      page += 1
      if at == 0 { bookmark(plan.flow.mark) }
      flow-page(plan.flow.part, plan.flow.sections, plan.units, p, at == plan.pages.len() - 1)
      v(1fr)
      foot(page, total, s)
    }
  }
  if data.allergens != none {
    pagebreak()
    page += 1
    allergens-page()
    v(1fr)
    foot(page, total, s)
  }
}
