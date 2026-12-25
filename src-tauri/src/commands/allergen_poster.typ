// The poster of the allergens of a recipe (CPT-26.10), one A4 page as the page "Impression" draws
// it (`poster` of docs/design/prune-a/build/print.mjs, `allergenes-affiche.pdf`): its data is read
// as `sys.inputs`, written by `allergen_poster.rs`, every word and colour the core's, the colours
// already greys for a print in black and white. A length is given in the pixels of the mockup
// (`px`), its page 210 mm wide; the margins are 15 mm.
//
// The venue and "Allergènes", the recipe's badge, category and name, "Contient" with a box for each
// allergen, its icon on a dark mark, its name and what brings it, then "Peut contenir" with the
// traces in dashed boxes, the mark dashed too, so that a trace reads apart in black and white; the
// foot at the bottom. The page is one: the boxes are drawn at the largest of their sizes whose
// lines all fit above the foot, two a line, three a line once small.

#let data = sys.inputs
#let px = 0.75pt
#let ink = rgb(data.colours.ink)
#let frame = rgb(data.colours.frame)
#let kicker-ink = rgb(data.colours.kicker)
#let muted = rgb(data.colours.muted)
#let rule = rgb(data.colours.rule)
#let titles = "Bricolage Grotesque"
#let margin = 15mm
#let room = 210mm - 2 * margin
#let gap = 7mm

#set document(title: data.title)
#set page(paper: "a4", margin: margin)
#set text(font: "Inter", size: 12pt, fill: ink, lang: "fr", hyphenate: false)
#set par(leading: 0.42em, spacing: 0pt)

// A kicker: small capitals of the muted ink, spaced.
#let kicker(words) = text(size: 8pt, weight: "bold", tracking: 0.08em, fill: kicker-ink, upper(words))

// The badge of the recipe: its icon in the ink of its colour, on its ground, ringed.
#let badge = {
  let size = 72 * px
  box(
    width: size,
    height: size,
    radius: 0.28 * size,
    fill: rgb(data.badge.soft),
    stroke: 1 * px + rgb(data.badge.ring),
    align(center + horizon, if data.badge.icon != none { image(data.badge.icon, width: 0.58 * size) }),
  )
}

// The head: the venue and "Allergènes", then the badge beside the category and the name.
#let head = {
  grid(columns: (1fr, auto), kicker(data.venue), kicker("Allerg\u{E8}nes"))
  v(14mm)
  grid(
    columns: (auto, 1fr),
    column-gutter: 16 * px,
    align: horizon,
    badge,
    {
      if data.category != "" {
        kicker(data.category)
        v(6 * px)
      }
      par(leading: 0.3em, text(font: titles, weight: "extrabold", size: 34pt, tracking: -0.01em, data.name))
    },
  )
}

// A box of the poster at the scale `s`, `height` high or as high as it needs: its mark, its name
// and what brings it; dashed for a trace.
#let entry(it, s, trace, height: auto) = {
  let line = if trace { (paint: frame, thickness: 2.5 * px, dash: "dashed") } else { 2.5 * px + frame }
  let mark = 104 * px * s
  block(width: 100%, height: height, stroke: line, radius: 18 * px, inset: 8mm * s, breakable: false, {
    box(
      width: mark,
      height: mark,
      radius: 26 * px * s,
      fill: if trace { none } else { frame },
      stroke: if trace { line } else { none },
      align(center + horizon, image(it.icon, width: 60 * px * s)),
    )
    v(14 * px * s)
    par(leading: 0.38em, text(font: titles, weight: "extrabold", size: 30pt * s, it.name))
    v(8 * px + 4 * px * s)
    text(size: calc.max(9pt, 12pt * s), fill: muted, it.brought)
  })
}

// The boxes `columns` a line, each line as high as its highest box, 62 mm at least at full size.
#let boxes(items, s, columns, trace) = {
  let width = (room - (columns - 1) * gap) / columns
  let lines = range(calc.ceil(items.len() / columns)).map(at => items.slice(at * columns, calc.min(items.len(), (at + 1) * columns)))
  stack(spacing: gap, ..lines.map(line => {
    let high = calc.max(62mm * s, ..line.map(it => measure(entry(it, s, trace), width: width).height))
    grid(columns: (width,) * columns, column-gutter: gap, ..line.map(it => entry(it, s, trace, height: high)))
  }))
}

// What the page says above its foot, the boxes at the scale `s`.
#let body(s, columns) = {
  head
  if data.contained.len() > 0 {
    v(calc.max(8mm, 14mm * s))
    kicker("Contient")
    v(6mm * calc.max(s, 0.6))
    boxes(data.contained, s, columns, false)
  }
  if data.traces.len() > 0 {
    v(calc.max(8mm, 12mm * s))
    kicker("Peut contenir")
    v(6mm * calc.max(s, 0.6))
    boxes(data.traces, s, columns, true)
  }
}

// The foot: what the poster is of and its day, then the day it is printed, under a rule.
#let foot = block(width: 100%, stroke: (top: 1 * px + rule), inset: (top: 6 * px), text(
  size: 8.5pt,
  fill: muted,
  grid(columns: (1fr, auto), column-gutter: 12pt, data.foot, data.printed),
))

// The largest size whose lines all fit above the foot, with room between them.
#context {
  let above = 297mm - 2 * margin - measure(foot, width: room).height - 6mm
  let sizes = ((1, 2), (0.85, 2), (0.72, 2), (0.6, 2), (0.5, 3), (0.42, 3), (0.36, 3), (0.3, 3))
  let fits = sizes.filter(((s, columns)) => measure(body(s, columns), width: room).height <= above)
  let (s, columns) = fits.at(0, default: sizes.last())
  body(s, columns)
  v(1fr)
  foot
}
