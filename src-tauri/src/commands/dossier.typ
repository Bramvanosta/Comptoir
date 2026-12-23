// The dossier of the forecast (CPT-27.16), in A4 landscape, as the mockups draw it
// (`Previsionnel-pdf-*`, docs/design/prune-a/build/screens-m4.mjs): its data is read as
// `sys.inputs`, written by `forecast_dossier.rs`, every figure and sentence the core's. A length
// is given in the points of the mockups, a page 1112 of them wide (`u`). The venue's colour is
// the cover, the rule of each page, the charts and the chips; a figure of trouble under zero is
// red with its minus sign; nothing is green.

#let data = sys.inputs
#let u = 0.7571pt
#let acc = rgb(data.colour)
#let tint = acc.lighten(92%)
#let ink = rgb("#241c27")
#let soft = rgb("#5d5563")
#let bad = rgb("#b3261e")
#let rule = rgb("#e6e1e6")
#let titles = "Bricolage Grotesque"
#let left-x = 53 * u
#let width = 1006 * u

#set document(title: data.head + ", " + data.venue)
#set text(font: "Inter", size: 13 * u, fill: ink, lang: "fr", hyphenate: false)
#set par(leading: 0.55em, spacing: 0.9em)

// ---------- the parts every page shares ----------

// The logo: the icon on the venue's colour, or the first letter of its name; on the cover, the
// icon or the letter in the colour on white.
#let mark(size, inverse: false) = {
  let ground = if inverse { white } else { acc }
  let on = if inverse { acc } else { white }
  box(width: size, height: size, radius: size / 2, fill: ground, align(center + horizon, {
    if "image" in data.logo {
      image(if inverse { data.logo.image } else { data.logo.white }, width: size * 0.56)
    } else {
      text(font: titles, weight: "extrabold", size: size * 0.5, fill: on, data.logo.letter)
    }
  }))
}

// A heading of a part of a page, in the face of the titles.
#let heading-of(title, size: 16 * u) = text(font: titles, weight: "extrabold", size: size, fill: ink, title)

// A figure of a table: red with its minus sign when it is of trouble.
#let figure-of(it) = if type(it) == dictionary {
  text(fill: if it.bad { bad } else { ink }, it.text)
} else if it == none { [] } else { it }

// A table as the mockups draw it: its head on the tint under a rule of the colour, a hairline
// under each row, a total under a rule of ink.
#let ruled(columns, aligns, head, rows, total: none) = {
  let cells = ()
  for row in rows {
    cells += row.map(c => text(size: 12.5 * u, figure-of(c)))
    cells.push(table.hline(stroke: 1 * u + rule))
  }
  if total != none {
    cells.push(table.hline(stroke: 1.5 * u + ink))
    cells += total.map(c => text(size: 12.5 * u, weight: "bold", figure-of(c)))
  }
  table(
    columns: columns,
    align: (x, y) => aligns.at(x) + horizon,
    stroke: none,
    inset: (x: 10 * u, y: 10 * u),
    fill: (x, y) => if y == 0 { tint } else { none },
    table.header(..head.map(h => text(size: 12.5 * u, weight: "semibold", h))),
    table.hline(stroke: 1.5 * u + acc.lighten(35%)),
    ..cells,
  )
}

// The chip of a source: filled when it is firm (measured, a contract, a quote), outlined otherwise.
#let chip(it) = box(
  inset: (x: 6 * u, y: 2.5 * u),
  radius: 3 * u,
  baseline: 2.5 * u,
  stroke: 1 * u + acc,
  fill: if it.firm { acc } else { white },
  text(size: 10.5 * u, weight: "bold", fill: if it.firm { white } else { acc }, it.text),
)

// A note of a page: what a cost missing leaves out.
#let note-of(p) = {
  let note = p.at("note", default: none)
  if note != none {
    v(14 * u)
    text(size: 11.5 * u, style: "italic", fill: soft, note)
  }
}

// A page of the dossier but the cover: the head (the logo, the venue, the dossier), the thin
// rule of the colour, its number and its title, its sentence to retain, the footer.
#let framed(p, number, body) = page(width: 297mm, height: 210mm, margin: 0pt, {
  place(top + left, dx: left-x, dy: 32 * u, box(width: width, grid(
    columns: (auto, 1fr, auto),
    column-gutter: 10 * u,
    align: horizon,
    mark(26 * u),
    text(size: 13 * u, weight: "semibold", data.venue),
    text(size: 12 * u, fill: soft, data.head),
  )))
  place(top + left, dx: left-x, dy: 69 * u, line(length: width, stroke: 2 * u + acc))
  place(top + left, dx: left-x, dy: 724 * u, box(width: width, grid(
    columns: (1fr, auto),
    text(size: 11 * u, fill: soft, data.footer),
    text(size: 11 * u, fill: soft, str(number) + " sur " + str(data.total)),
  )))
  pad(left: left-x, right: left-x, top: 92 * u, {
    let shown = if number < 10 { "0" + str(number) } else { str(number) }
    block(below: 0pt, {
      text(size: 14 * u, weight: "bold", fill: acc, shown)
      h(14 * u)
      text(font: titles, weight: "extrabold", size: 27 * u, p.title)
    })
    let lead = p.at("lead", default: none)
    if lead != none {
      v(18 * u)
      block(stroke: (left: 4 * u + acc), inset: (left: 15 * u, y: 3 * u), text(size: 16 * u, lead))
      v(22 * u)
    } else {
      v(26 * u)
    }
    body
  })
})

// ---------- the pages ----------

// The cover: the venue on its colour, then what is essential, what it rests on, the three years
// and what the dossier holds.
#let cover(p) = page(width: 297mm, height: 210mm, margin: 0pt, {
  place(top + left, rect(width: 396 * u, height: 100%, fill: acc, stroke: none))
  place(top + left, dx: 40 * u, dy: 47 * u, mark(95 * u, inverse: true))
  place(bottom + left, dx: 40 * u, dy: -34 * u, box(width: 320 * u, {
    set text(fill: white)
    text(size: 12 * u, tracking: 1.2 * u, upper("Dossier prévisionnel"))
    v(12 * u)
    par(leading: 0.3em, text(font: titles, weight: "extrabold", size: 42 * u, data.venue))
    v(14 * u)
    text(size: 15.5 * u, data.years)
    linebreak()
    text(size: 15.5 * u, p.activity)
    v(26 * u)
    text(size: 11.5 * u, p.drawn_up)
  }))
  place(top + left, dx: 443 * u, dy: 46 * u, box(width: 621 * u, {
    heading-of("L'essentiel", size: 17 * u)
    v(10 * u)
    grid(
      columns: (1fr, 1fr),
      column-gutter: 14 * u,
      row-gutter: 14 * u,
      ..p.essential.map(k => block(
        width: 100%,
        fill: tint,
        stroke: (top: 3 * u + acc),
        inset: (x: 16 * u, top: 14 * u, bottom: 12 * u),
        stack(
          spacing: 6 * u,
          text(size: 11.5 * u, fill: soft, k.label),
          text(size: 25 * u, weight: "bold", fill: if k.bad { bad } else { ink }, k.value),
          text(size: 11.5 * u, fill: soft, k.detail),
        ),
      ))
    )
    v(22 * u)
    heading-of("Sur quoi il repose", size: 17 * u)
    v(8 * u)
    grid(
      columns: (78 * u, 1fr),
      row-gutter: 11 * u,
      ..p.rests.map(r => (text(weight: "bold", r.at(0)), r.at(1))).flatten()
    )
    v(22 * u)
    heading-of("Sur trois ans", size: 17 * u)
    v(10 * u)
    ruled(
      (1fr,) + p.columns.map(_ => 67 * u),
      (left,) + p.columns.map(_ => right),
      ([],) + p.columns,
      p.three.map(r => (r.label,) + r.cells),
    )
    note-of(p)
  }))
  if p.contents != none {
    place(bottom + left, dx: 443 * u, dy: -32 * u, box(width: 621 * u, {
      line(length: 100%, stroke: 1 * u + rule)
      v(8 * u)
      text(size: 11.5 * u, fill: soft, p.contents)
    }))
  }
})

// The project: the presentation and its facts, then the turnover of the first year month by month.
#let project(p, number) = framed(p, number, {
  grid(
    columns: (1fr, 402 * u),
    column-gutter: 36 * u,
    {
      set text(size: 14 * u)
      for paragraph in p.paragraphs { par(paragraph) }
    },
    block(width: 100%, fill: tint, inset: (x: 18 * u, y: 14 * u), grid(
      columns: (auto, 1fr),
      column-gutter: 16 * u,
      row-gutter: 10 * u,
      ..p.facts.map(f => (text(fill: soft, f.at(0)), text(weight: "semibold", f.at(1)))).flatten()
    )),
  )
  v(26 * u)
  heading-of(p.chart)
  v(14 * u)
  grid(
    columns: p.bars.map(_ => 1fr),
    column-gutter: 12 * u,
    ..p.bars.map(b => box(height: 172 * u, width: 100%, align(bottom + center, stack(
      dir: ttb,
      spacing: 5 * u,
      text(size: 11.5 * u, b.text),
      rect(width: 100%, height: b.value * 150 * u, fill: acc, stroke: none),
    ))))
  )
  line(length: 100%, stroke: 1 * u + ink)
  v(4 * u)
  grid(
    columns: p.bars.map(_ => 1fr),
    column-gutter: 12 * u,
    ..p.bars.map(b => align(center, text(size: 11.5 * u, fill: soft, b.month)))
  )
})

// ---------- the dossier ----------

#for (at, p) in data.pages.enumerate() {
  let number = at + 1
  if p.kind == "cover" { cover(p) }
  else if p.kind == "project" { project(p, number) }
}
