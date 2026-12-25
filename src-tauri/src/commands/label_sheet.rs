//! A sheet of labels (CPT-26.11, CPT-26.12): its paper, the size of a label, where the first is,
//! and how many go across and down, each length in hundredths of a millimetre, the product labels
//! starting 0,45 mm from the top (AL, choice 25). One change of a constant moves every label of its
//! format, as Bram's own sheets will ask, the reference of which is an open point of
//! `questions.md`.

/// A sheet of labels in hundredths of a millimetre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabelSheet {
    pub paper: (u32, u32),
    pub label: (u32, u32),
    pub first: (u32, u32),
    pub across: u32,
    pub down: u32,
}

impl LabelSheet {
    /// How many labels a sheet holds.
    pub const fn per_sheet(&self) -> u32 {
        self.across * self.down
    }

    /// Where the label at `at` on its sheet is, its left and its top, in hundredths of a
    /// millimetre: a line after the other, from the left.
    pub const fn place_of(&self, at: u32) -> (u32, u32) {
        (
            self.first.0 + (at % self.across) * self.label.0,
            self.first.1 + (at / self.across) * self.label.1,
        )
    }

    /// What a sheet is, under its preview: `A4, 8 étiquettes de 105 × 74 mm`.
    pub(super) fn shown(&self) -> String {
        format!(
            "A4, {} \u{E9}tiquettes de {} \u{D7} {} mm",
            self.per_sheet(),
            millimetres(self.label.0),
            millimetres(self.label.1)
        )
    }

    /// How many sheets the labels take, one at least.
    pub(super) fn sheets_for(&self, labels: u32) -> u32 {
        labels.div_ceil(self.per_sheet()).max(1)
    }

    /// How many labels are on the sheets, of how many places: `8 sur 8`, `12 sur 16, 2 feuilles`.
    pub(super) fn count_shown(&self, labels: u32) -> String {
        let sheets = self.sheets_for(labels);
        let places = sheets * self.per_sheet();
        if sheets == 1 {
            format!("{labels} sur {places}")
        } else {
            format!("{labels} sur {places}, {sheets} feuilles")
        }
    }

    /// The places of a sheet, each with its size, as a source of Typst reads them.
    pub(super) fn places(&self) -> Vec<serde_json::Value> {
        (0..self.per_sheet())
            .map(|at| {
                let (x, y) = self.place_of(at);
                serde_json::json!({ "x": x, "y": y, "width": self.label.0, "height": self.label.1 })
            })
            .collect()
    }
}

/// A length in hundredths of a millimetre, in millimetres as French writes them: `105`, `42,3`,
/// `0,45`.
fn millimetres(hundredths: u32) -> String {
    let whole = hundredths / 100;
    match hundredths % 100 {
        0 => whole.to_string(),
        part if part % 10 == 0 => format!("{whole},{}", part / 10),
        part => format!("{whole},{part:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_is_written_in_millimetres_as_french_writes_them() {
        assert_eq!(millimetres(10_500), "105");
        assert_eq!(millimetres(4230), "42,3");
        assert_eq!(millimetres(45), "0,45");
        assert_eq!(millimetres(705), "7,05");
    }
}
