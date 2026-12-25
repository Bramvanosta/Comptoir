// The product labels (CPT-26.12): the sheets of labels of 70 × 42,3 mm the core places, each label
// at its place to the tenth of a millimetre, as `product_labels.rs` writes them into `sys.inputs`;
// every word, colour and place the core's. A label is drawn as `prodLabel` of
// docs/design/prune-a/build/screens-al.mjs draws it at its size (`AL-M7-produit-cookie`,
// `AL-R-produit-court`): padded 2,2 mm by 2,5 mm, its name in bold, "Ingrédients :" in bold before
// the list, its allergens in bold, "Peut contenir :" with the traces, "Pour 100 g :" with the
// declaration, 0,9 mm between them, the venue and the day at the foot in the muted ink. A length
// is given in hundredths of a millimetre.
//
// The text is Inter at 6,35 points, its x-height 1 118 of 2 048 units, 1,223 mm, the x-height of the
// system font at 6,8 points the mockup draws (1,22 mm), above the 1,2 mm of article 13(2) of
// Regulation (EU) 1169/2011; the name at 8 points, as the mockup's 8,6 points of the system font
// scale. The lines are 1,16 of the size apart, the name's 1,1, as the mockup sets them, the half of
// what the lines lack of the height of the font taken off above and below, as CSS does. The type
// never shrinks (AL, choice 30).
//
// Asked whether a label fits (`probe`), the source lays that label alone in a page of its size, its
// padding as margins: a page more says it does not. The sheets hold no cut: a sheet of labels is
// cut already. The preview marks the cuts, dashed, as the mockups draw the sheet (`outlined`).

#let data = sys.inputs
#let hundredths(value) = value * 0.01mm
#let ink = rgb(data.colours.ink)
#let padding = (x: 2.5mm, y: 2.2mm)
#let gap = 0.9mm
#let size = 6.35pt
// Inter's ascender and descender, 1 984 and 494 of its 2 048 units.
#let ascender = 1984 / 2048
#let descender = 494 / 2048
// The edges of a line `height` times the size high, centred on the font as CSS centres it.
#let edges(height) = {
  let half = (height - ascender - descender) / 2
  (top-edge: (ascender + half) * 1em, bottom-edge: -(descender + half) * 1em)
}

#let probe = "probe" in data
#let label-width = hundredths(data.label.width)
#let label-height = hundredths(data.label.height)

#set document(title: data.title)
#set page(
  width: if probe { label-width } else { hundredths(data.sheet.paper.width) },
  height: if probe { label-height } else { hundredths(data.sheet.paper.height) },
  margin: if probe { padding } else { 0pt },
)
#set text(font: "Inter", size: size, fill: ink, lang: "fr", hyphenate: false, ..edges(1.16))
#set par(leading: 0pt, spacing: gap, justify: false)
#set block(spacing: gap)

// What a label holds, from its name to its foot, the foot at the bottom of its room.
#let body(recipe) = {
  block(text(size: 8pt, weight: "bold", ..edges(1.1), recipe.name))
  if recipe.list.len() > 0 {
    par(recipe.list.map(run => if run.bold { text(weight: "bold", run.text) } else { run.text }).join())
  }
  if recipe.traces != none { par(recipe.traces) }
  if recipe.declaration != none { par(recipe.declaration) }
  v(1fr)
  par(text(fill: rgb(data.colours.foot), recipe.foot))
}

// A label at its place, clipped to its rectangle.
#let placed(label) = place(top + left, dx: hundredths(label.x), dy: hundredths(label.y), block(
  width: label-width,
  height: label-height,
  clip: true,
  inset: padding,
  body(data.sheet.recipes.at(label.recipe)),
))

// The cut of a place on the sheet, dashed, for the preview alone.
#let cut(place-of, filled) = place(top + left, dx: hundredths(place-of.x), dy: hundredths(place-of.y), rect(
  width: hundredths(place-of.width),
  height: hundredths(place-of.height),
  radius: 1mm,
  stroke: (paint: rgb(if filled { data.colours.cut } else { data.colours.empty-cut }), thickness: 0.35mm, dash: "dashed"),
))

#if probe {
  body(data.probe)
} else {
  let sheet = data.sheet
  for at in range(sheet.sheets) {
    if at > 0 { pagebreak() }
    let on-it = sheet.labels.filter(label => label.sheet == at)
    if sheet.outlined {
      for (place-at, place-of) in sheet.places.enumerate() { cut(place-of, place-at < on-it.len()) }
    }
    for label in on-it { placed(label) }
  }
}
