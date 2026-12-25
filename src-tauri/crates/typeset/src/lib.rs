//! A Typst source and the data given to it compiled into the bytes of a PDF.
//!
//! The source reads its data as `sys.inputs`, a dictionary of the values given. It is set in the
//! faces this crate embeds at build, [`TITLES`] and [`TEXT`], and reads no other file than the
//! images given beside it, by their names (`image("logo.png")`): nothing is read from the disk or
//! the system's fonts, no package is fetched, and the clock is never read, the date of the
//! document being the one given. So the same source, data, images and date give the same bytes.
//! An error of the source is answered with its line and Typst's message.

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::LazyLock;

use serde_json::{Map, Value as Json};
use typst::diag::{FileError, FileResult, PackageError, SourceDiagnostic};
use typst::foundations::{Array, Bytes, Datetime, Dict, Duration, Str, Value};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World, WorldExt};
use typst_layout::PagedDocument;
use typst_pdf::{PdfOptions, Timestamp};

/// The family of the titles: Bricolage Grotesque, in its extra bold, under the SIL Open Font
/// License (`fonts/bricolage-grotesque/OFL.txt`).
pub const TITLES: &str = "Bricolage Grotesque";

/// The family of the text: Inter, in its regular, italic, semi bold and bold, under the SIL Open
/// Font License (`fonts/inter/OFL.txt`).
pub const TEXT: &str = "Inter";

/// The faces embedded at build, each from its official release, its licence beside it.
const FACES: [&[u8]; 5] = [
    include_bytes!("../fonts/bricolage-grotesque/BricolageGrotesque-ExtraBold.ttf"),
    include_bytes!("../fonts/inter/Inter-Regular.ttf"),
    include_bytes!("../fonts/inter/Inter-Italic.ttf"),
    include_bytes!("../fonts/inter/Inter-SemiBold.ttf"),
    include_bytes!("../fonts/inter/Inter-Bold.ttf"),
];

/// The faces, read once, and the book Typst finds them in.
static FONTS: LazyLock<(LazyHash<FontBook>, Vec<Font>)> = LazyLock::new(|| {
    let fonts: Vec<Font> = FACES
        .iter()
        .flat_map(|face| Font::iter(Bytes::new(*face)))
        .collect();
    (LazyHash::new(FontBook::from_fonts(&fonts)), fonts)
});

/// The name the source is compiled under.
const MAIN: &str = "/main.typ";

/// The date of a document: its creation date in the PDF and Typst's `datetime.today()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// The date of a year, a month (1 to 12) and a day of that month; `None` for a day that does
    /// not exist.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        Datetime::from_ymd(year, month, day).map(|_| Self { year, month, day })
    }

    fn datetime(self) -> Datetime {
        Datetime::from_ymd(self.year, self.month, self.day).expect("a date checked by `new`")
    }

    fn midnight(self) -> Datetime {
        Datetime::from_ymd_hms(self.year, self.month, self.day, 0, 0, 0)
            .expect("a date checked by `new`")
    }
}

/// An image given beside the source, read by it under its name (`image("logo.png")`).
#[derive(Debug, Clone, Copy)]
pub struct Image<'a> {
    pub name: &'a str,
    pub bytes: &'a [u8],
}

/// One error of a compilation: the line of the source it is on, from 1, when it is on one, and
/// Typst's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: Option<usize>,
    pub message: String,
}

/// Why no PDF was made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The source does not compile: a call that does not exist, a file or a package it reads, a
    /// value it cannot take.
    Source(Vec<Problem>),
    /// The pages were laid out, and the PDF could not be written from them.
    Pdf(Vec<Problem>),
    /// An image's name is no path a source can read.
    ImageName(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (what, problems) = match self {
            Self::Source(problems) => ("the source does not compile", problems),
            Self::Pdf(problems) => ("the PDF cannot be written", problems),
            Self::ImageName(name) => return write!(f, "`{name}` is no name of an image"),
        };
        write!(f, "{what}")?;
        for problem in problems {
            match problem.line {
                Some(line) => write!(f, "; line {line}: {}", problem.message)?,
                None => write!(f, "; {}", problem.message)?,
            }
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

/// The PDF of `source`, which reads `data` as `sys.inputs` and the `images` by their names, dated
/// `date`.
pub fn typeset(
    source: &str,
    data: &Map<String, Json>,
    images: &[Image<'_>],
    date: Date,
) -> Result<Vec<u8>, Error> {
    let world = Typesetting::new(source, data, images, date)?;
    let pdf = typst::compile::<PagedDocument>(&world)
        .output
        .map_err(|errors| Error::Source(world.problems(&errors)))
        .and_then(|document| {
            let options = PdfOptions {
                timestamp: Some(Timestamp::new_utc(date.midnight())),
                ..PdfOptions::default()
            };
            typst_pdf::pdf(&document, &options)
                .map_err(|errors| Error::Pdf(world.problems(&errors)))
        });
    // Typst keeps what it computed for the next compilation of the same source; a document is
    // made once, so the cache is emptied rather than kept for the life of the process.
    typst::comemo::evict(0);
    pdf
}

/// How many pages `source` lays out, reading `data` and the `images` as `typeset` does, without
/// writing the PDF: what tells whether a content holds in a page of a size given, which a page
/// more says it does not.
pub fn page_count(
    source: &str,
    data: &Map<String, Json>,
    images: &[Image<'_>],
    date: Date,
) -> Result<usize, Error> {
    let world = Typesetting::new(source, data, images, date)?;
    let pages = typst::compile::<PagedDocument>(&world)
        .output
        .map(|document| document.pages().len())
        .map_err(|errors| Error::Source(world.problems(&errors)));
    typst::comemo::evict(0);
    pages
}

/// What Typst reads while it compiles: the source, its data, its images, the embedded faces and
/// the date given.
struct Typesetting {
    library: LazyHash<Library>,
    main: Source,
    images: HashMap<FileId, Bytes>,
    date: Date,
}

impl Typesetting {
    fn new(
        source: &str,
        data: &Map<String, Json>,
        images: &[Image<'_>],
        date: Date,
    ) -> Result<Self, Error> {
        let inputs: Dict = data
            .iter()
            .map(|(key, value)| (Str::from(key.as_str()), value_of(value)))
            .collect();
        let images = images
            .iter()
            .map(|image| {
                let id =
                    file_id(image.name).ok_or_else(|| Error::ImageName(image.name.to_string()))?;
                Ok((id, Bytes::new(image.bytes.to_vec())))
            })
            .collect::<Result<_, Error>>()?;
        let main = file_id(MAIN).expect("the name of the source is a path");
        Ok(Self {
            library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
            main: Source::new(main, source.to_string()),
            images,
            date,
        })
    }

    /// The errors Typst answered, each on its line of the source when it is on one.
    fn problems(&self, errors: &[SourceDiagnostic]) -> Vec<Problem> {
        errors
            .iter()
            .map(|error| Problem {
                line: error
                    .span
                    .id()
                    .filter(|id| *id == self.main.id())
                    .and_then(|_| self.range(error.span))
                    .and_then(|range| self.main.lines().byte_to_line(range.start))
                    .map(|line| line + 1),
                message: error.message.to_string(),
            })
            .collect()
    }

    /// Why a file is not given: a package is never fetched, and any other path is not there.
    fn refused(id: FileId) -> FileError {
        match id.get().root() {
            VirtualRoot::Package(spec) => FileError::Package(PackageError::NotFound(spec.clone())),
            VirtualRoot::Project => FileError::NotFound(PathBuf::from(id.vpath().get_with_slash())),
        }
    }
}

impl World for Typesetting {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &FONTS.0
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else if self.images.contains_key(&id) {
            Err(FileError::NotSource)
        } else {
            Err(Self::refused(id))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main.id() {
            Ok(Bytes::from_string(self.main.clone()))
        } else {
            self.images
                .get(&id)
                .cloned()
                .ok_or_else(|| Self::refused(id))
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.1.get(index).cloned()
    }

    /// The date given, whatever the offset asked: the clock is never read.
    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        Some(self.date.datetime())
    }
}

/// The file of the project a name reads, `logo.png` as `/logo.png`; `None` for no path.
fn file_id(name: &str) -> Option<FileId> {
    let path = VirtualPath::new(name).ok()?;
    Some(RootedPath::new(VirtualRoot::Project, path).intern())
}

/// A value of the data as Typst reads it: an object a dictionary, a list an array, a whole number
/// an integer, any other number a float.
fn value_of(json: &Json) -> Value {
    match json {
        Json::Null => Value::None,
        Json::Bool(value) => Value::Bool(*value),
        Json::Number(number) => match number.as_i64() {
            Some(whole) => Value::Int(whole),
            None => Value::Float(number.as_f64().unwrap_or(f64::NAN)),
        },
        Json::String(text) => Value::Str(Str::from(text.as_str())),
        Json::Array(values) => Value::Array(values.iter().map(value_of).collect::<Array>()),
        Json::Object(entries) => Value::Dict(
            entries
                .iter()
                .map(|(key, value)| (Str::from(key.as_str()), value_of(value)))
                .collect::<Dict>(),
        ),
    }
}
