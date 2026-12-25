//! The layers' dependency rule, where the compiler does not hold it.
//!
//! The kernel, the contexts and the adapters are crates of their own under `crates/`: each names
//! only what its manifest lists and no crate above it, so the compiler refuses a forbidden `use`.
//! What is left to check is those manifests, read here, every member of the workspace, also one
//! added later:
//!
//! - no member lists a shell or a wire format (Tauri, specta, schemars): only the app crate does;
//! - no member lists a crate of I/O (a database, an async runtime, a network client), but the
//!   adapters named in `IO_ADAPTERS`: the kernel and every domain and application stay pure;
//! - no member but an adapter lists a store, in any table: the kernel, the journal, a context
//!   and a test crate reach one through ports alone; no context lists another. The app crate
//!   composes them. Every member is a context but those named in `NOT_CONTEXTS`, so a context
//!   added later is held to the rule;
//! - a package that serves any project (`PACKAGES`: the client of Claude's API, the PDF engine)
//!   lists no crate of the workspace, so no context and no store: another project takes it as it is;
//! - a test crate (`TEST_CRATES`, the example data) is listed only among dev-dependencies, or by
//!   the app crate as an optional dependency that no feature of the release turns on, so that no
//!   production build holds it; it lists no store and no context itself.
//! - no build of the product turns on the test support (`test-support`) of a crate of the
//!   workspace: no entry of what is built, and no feature the release reaches, names it;
//! - only the app crate reads the clock of the machine: no manifest under `crates/` (nor the
//!   table `[workspace.dependencies]` they inherit) turns on chrono's `clock` or `now`, and no
//!   source under `crates/` names `Local`, `Utc::now` or `SystemTime::now`. Cargo unifies the
//!   features of chrono across one build, so the compiler alone would let a crate name them once
//!   the app crate turns on `clock`.
//! - the tz database is allowed in the kernel alone, without the clock (CPT-12.5): jiff, which
//!   carries it, is listed under `crates/` by the kernel only, without its default features and
//!   without those that read the clock or the zone of the system (`JIFF_CLOCK_FEATURES`); no
//!   member lists `iana-time-zone`, which reads the system's zone; no source under `crates/` names
//!   `Timestamp::now`, `Zoned::now` or `TimeZone::system`.
//! - the journeys' shell stays out of the release: the release turns on neither the feature
//!   `journeys` nor a dependency that feature turns on. Tauri's bundler adds to the application
//!   every binary the release builds and every file of `src/bin/`: a binary under `src/bin/` is one
//!   the release builds and ships (the MCP server), declared with its path, and requires no
//!   feature the release leaves off.
//!
//! - every font of the repository sits beside its licence (`OFL.txt` or a `LICENSE` file in its
//!   folder).
//!
//! A test fails here naming each manifest and each entry that breaks the rule.

use std::collections::HashMap;
use std::path::Path;

/// Crates only the app crate lists: the shell and the wire formats.
const SHELL_CRATES: &[&str] = &["tauri", "specta", "tauri-specta", "schemars"];

/// Families of crates only the app crate lists: `tauri-*`, `specta-*`.
const SHELL_FAMILIES: &[&str] = &["tauri-", "specta-"];

/// Crates of I/O, which only an adapter lists.
const IO_CRATES: &[&str] = &[
    "sqlx",
    "libsqlite3-sys",
    "rusqlite",
    "tokio",
    "async-std",
    "smol",
    "reqwest",
    "hyper",
    "rmcp",
];

/// The members (folders under `crates/`) that are adapters, and so may list a crate of I/O.
const IO_ADAPTERS: &[&str] = &["sqlite", "claude-api"];

/// The members that are not bounded contexts: the kernel, the journal and the catalogue of the
/// icons, which every context may list, the adapters, and the test crates, which the tests of every context may list. Every other
/// member, the crate `comptoir-<member>`, is a context, which lists no other and no store. The app
/// crate, the root of the workspace, is no member under `crates/`.
const NOT_CONTEXTS: &[&str] = &[
    "kernel",
    "journal",
    "icons",
    "sqlite",
    "claude-api",
    "typeset",
    "workbook",
    "example-data",
];

/// The members that are packages serving any project: they name nothing of Comptoir, so they list
/// no crate of the workspace, no context and no store.
const PACKAGES: &[&str] = &["claude-api", "typeset", "workbook"];

/// The members that are test and development code: the example data. No production build holds
/// one, and one lists no store and no context, as a context does not.
const TEST_CRATES: &[&str] = &["example-data"];

/// The feature a release build turns on: the default ones (`pnpm tauri build`).
const FEATURE_OF_THE_RELEASE: &str = "default";

/// The feature of the journeys' shell, which no build of the release turns on.
const FEATURE_OF_THE_JOURNEYS: &str = "journeys";

/// The folder whose every file Tauri's bundler adds to the application as a binary.
const FOLDER_OF_BUNDLED_BINARIES: &str = "src/bin/";

/// One dependency a manifest lists: its key, the crate, whether it inherits its crate from the
/// workspace, the table that lists it, whether it is optional, the entry that lists it, as
/// written, and every line of its value, joined, so that a value written on several lines is read
/// whole.
#[derive(Debug, PartialEq)]
struct Dependency {
    key: String,
    krate: String,
    inherited: bool,
    kind: Kind,
    optional: bool,
    entry: String,
    written: String,
}

/// The table a dependency is listed in.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// `[dependencies]`, `[build-dependencies]` and their tables per target: in what is built.
    Built,
    /// `[dev-dependencies]` and their tables per target: in the tests and the examples alone.
    Dev,
    /// `[workspace.dependencies]`: a version the members share, which lists nothing by itself.
    Workspace,
}

/// The dependencies a manifest lists, in every dependency table (`[dependencies]`,
/// `[dev-dependencies]`, `[build-dependencies]`, `[target.….dependencies]`, and a table of one
/// dependency such as `[dependencies.tauri]`). A crate renamed with `package` is its real name;
/// one inherited with `workspace = true` is resolved by `resolved`.
fn dependencies(manifest: &str) -> Vec<Dependency> {
    let mut found: Vec<Dependency> = Vec::new();
    let mut table = Table::Other;
    let mut depth = 0;
    for line in manifest.lines() {
        let code = without_comment(line).trim();
        if depth == 0 && code.starts_with('[') {
            table = Table::of(code);
            if let Table::One(key, kind) = &table {
                found.push(Dependency {
                    key: key.clone(),
                    krate: key.clone(),
                    inherited: false,
                    kind: *kind,
                    optional: false,
                    entry: code.to_string(),
                    written: String::new(),
                });
            }
            continue;
        }
        let at_key = depth == 0 && !code.is_empty();
        depth += nesting(code);
        if !at_key {
            if let (Table::Many(..) | Table::One(..), Some(last)) = (&table, found.last_mut()) {
                last.written = format!("{} {code}", last.written);
            }
            continue;
        }
        let key = key_of(code);
        match &table {
            Table::Many(header, kind) => found.push(Dependency {
                krate: package_of(code).unwrap_or_else(|| key.clone()),
                inherited: inherits(code),
                kind: *kind,
                optional: is_optional(code),
                key,
                entry: format!("{header} {code}"),
                written: code.to_string(),
            }),
            Table::One(..) => {
                let Some(last) = found.last_mut() else {
                    continue;
                };
                // The keys of a table of one dependency are read as those of an inline table.
                last.written = format!("{}, {code}", last.written);
                let package = package_of(code);
                let inherited = inherits(code);
                let optional = is_optional(code);
                if package.is_some() || inherited || optional {
                    last.krate = package.unwrap_or_else(|| last.krate.clone());
                    last.inherited |= inherited;
                    last.optional |= optional;
                    last.entry = format!("{} {code}", last.entry);
                }
            }
            Table::Other => {}
        }
    }
    found
}

/// The table a header opens.
enum Table {
    /// A table of dependencies, one per key; its header as written, and its kind.
    Many(String, Kind),
    /// A table of one dependency, named by its header, and its kind.
    One(String, Kind),
    /// Any other table.
    Other,
}

impl Table {
    fn of(header: &str) -> Self {
        let path: Vec<String> = header
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split('.')
            .map(|segment| unquoted(segment.trim()))
            .collect();
        let is_dependencies = |segment: &String| segment.ends_with("dependencies");
        let kind = |table: &String| {
            if path.first().is_some_and(|first| first == "workspace") {
                Kind::Workspace
            } else if table == "dev-dependencies" {
                Kind::Dev
            } else {
                Kind::Built
            }
        };
        match path.as_slice() {
            [.., last] if is_dependencies(last) => Self::Many(header.to_string(), kind(last)),
            [.., table, krate] if is_dependencies(table) => Self::One(krate.clone(), kind(table)),
            _ => Self::Other,
        }
    }
}

/// The characters of a line that are outside its strings, basic (`"`) or literal (`'`), with
/// their places; the quotes themselves are left out.
fn outside_strings(line: &str) -> Vec<(usize, char)> {
    let mut quote: Option<char> = None;
    let mut outside = Vec::new();
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (None, _) => outside.push((at, c)),
            (Some(open), _) if c == open => quote = None,
            (Some(_), _) => {}
        }
    }
    outside
}

/// The line without its comment: a `#` outside a string.
fn without_comment(line: &str) -> &str {
    match outside_strings(line).into_iter().find(|&(_, c)| c == '#') {
        Some((at, _)) => &line[..at],
        None => line,
    }
}

/// How much deeper a line leaves the value it opens: `{` and `[` against `}` and `]`, outside
/// strings, so that the lines of a value written on several lines are not taken for keys.
fn nesting(code: &str) -> i32 {
    outside_strings(code)
        .into_iter()
        .map(|(_, c)| match c {
            '{' | '[' => 1,
            '}' | ']' => -1,
            _ => 0,
        })
        .sum()
}

/// The first segment of a line's key: `tauri` in `tauri = "2"` and in `tauri.workspace = true`.
fn key_of(code: &str) -> String {
    let key = code.split(['=', '.']).next().unwrap_or_default().trim();
    unquoted(key)
}

/// The text after `name =`, where `name` is a key outside strings: `true }` for `workspace` in
/// `x = { workspace = true }` and in `x.workspace = true`.
fn value_of<'a>(code: &'a str, name: &str) -> Option<&'a str> {
    let outside = outside_strings(code);
    let is_outside = |at: usize| outside.iter().any(|&(place, _)| place == at);
    code.match_indices(name).find_map(|(at, _)| {
        let before = code[..at].trim_end().chars().next_back();
        let starts_a_key = before.is_none_or(|c| matches!(c, '{' | ',' | '.'));
        let after = code[at + name.len()..].trim_start().strip_prefix('=')?;
        (is_outside(at) && starts_a_key).then(|| after.trim_start())
    })
}

/// The crate an entry renames: `tauri` in `shell = { package = "tauri" }` and in `package =
/// 'tauri'`.
fn package_of(code: &str) -> Option<String> {
    string_value(value_of(code, "package")?)
}

/// Whether an entry inherits its dependency from the workspace: `x.workspace = true`,
/// `x = { workspace = true }`, or `workspace = true` in a table of one dependency.
fn inherits(code: &str) -> bool {
    value_of(code, "workspace").is_some_and(|value| value.starts_with("true"))
}

/// Whether an entry makes its dependency optional: `x = { version = "1", optional = true }`, or
/// `optional = true` in a table of one dependency.
fn is_optional(code: &str) -> bool {
    value_of(code, "optional").is_some_and(|value| value.starts_with("true"))
}

/// The string a value starts with, basic or literal: `tauri` in `"tauri", version = "2" }`.
fn string_value(value: &str) -> Option<String> {
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let (string, _) = value[1..].split_once(quote)?;
    Some(string.to_string())
}

/// The crates the workspace's manifest lists under `[workspace.dependencies]`, by key.
fn workspace_crates(root: &str) -> HashMap<String, String> {
    dependencies(root)
        .into_iter()
        .filter(|dependency| dependency.entry.starts_with("[workspace.dependencies]"))
        .map(|dependency| (dependency.key, dependency.krate))
        .collect()
}

/// The dependencies of a member, each inherited one named by the crate the workspace gives it.
fn resolved(manifest: &str, root: &str) -> Vec<Dependency> {
    let workspace = workspace_crates(root);
    dependencies(manifest)
        .into_iter()
        .map(|mut dependency| {
            if let Some(krate) = workspace
                .get(&dependency.key)
                .filter(|_| dependency.inherited)
            {
                dependency.krate = krate.clone();
            }
            dependency
        })
        .collect()
}

/// The features a manifest declares, each with what it turns on, as written: `["dep:tauri",
/// "desktop"]`. A value written on several lines is read whole.
fn features(manifest: &str) -> HashMap<String, Vec<String>> {
    let mut found: HashMap<String, Vec<String>> = HashMap::new();
    let mut in_features = false;
    let mut feature = String::new();
    let mut depth = 0;
    for line in manifest.lines() {
        let code = without_comment(line).trim();
        if depth == 0 && code.starts_with('[') {
            in_features = code == "[features]";
            continue;
        }
        let value = if depth == 0 {
            feature = key_of(code);
            code.split_once('=').map_or("", |(_, value)| value)
        } else {
            code
        };
        depth += nesting(code);
        if in_features && !feature.is_empty() {
            found
                .entry(feature.clone())
                .or_default()
                .extend(strings_in(value));
        }
    }
    found
}

/// The strings a value holds, basic or literal: `dep:tauri` and `desktop` in
/// `["dep:tauri", 'desktop']`.
fn strings_in(value: &str) -> Vec<String> {
    let mut strings = Vec::new();
    let mut rest = value;
    while let Some(at) = rest.find(['"', '\'']) {
        let Some(string) = string_value(&rest[at..]) else {
            break;
        };
        rest = &rest[at + string.len() + 2..];
        strings.push(string);
    }
    strings
}

/// Whether a build with the features of the release turns on the optional dependency of `key`:
/// the feature of the release and every feature it turns on, followed, name it by `dep:key`, by
/// `key/feature` (not the weak `key?/feature`, which never turns it on), or by its implicit
/// feature `key`.
fn release_turns_on(manifest: &str, key: &str) -> bool {
    let features = features(manifest);
    let mut followed: Vec<&str> = Vec::new();
    let mut to_follow = vec![FEATURE_OF_THE_RELEASE];
    while let Some(feature) = to_follow.pop() {
        if followed.contains(&feature) {
            continue;
        }
        followed.push(feature);
        if feature == key {
            return true;
        }
        for turned_on in features.get(feature).into_iter().flatten() {
            let names_it = turned_on.strip_prefix("dep:") == Some(key)
                || turned_on
                    .split_once('/')
                    .is_some_and(|(krate, _)| krate == key);
            if names_it {
                return true;
            }
            if !turned_on.contains([':', '/']) {
                to_follow.push(turned_on);
            }
        }
    }
    false
}

/// What a manifest, shown as `shown`, breaks of the rule of the test crates: one line per entry
/// that lists a test crate where a production build holds it. Only the app crate (`is_the_app`)
/// may list one as an optional dependency, which no feature of the release turns on.
fn test_crate_breaches(shown: &str, manifest: &str, root: &str, is_the_app: bool) -> Vec<String> {
    resolved(manifest, root)
        .into_iter()
        .filter(|dependency| {
            member_of(&dependency.krate).is_some_and(|member| TEST_CRATES.contains(&member))
        })
        .filter(|dependency| dependency.kind == Kind::Built)
        .filter(|dependency| {
            !(is_the_app && dependency.optional && !release_turns_on(manifest, &dependency.key))
        })
        .map(|dependency| {
            format!(
                "{shown}: `{}` lists `{}`, a test crate, which only the tests list, or the app crate behind a feature the release never turns on",
                dependency.entry, dependency.krate
            )
        })
        .collect()
}

/// The feature of a member that turns on its test support: its builders, its doubles, its contract
/// suites, and for an adapter what stands in for a table not kept yet.
const TEST_SUPPORT: &str = "test-support";

/// The features an entry turns on: `test-support` in `x = { workspace = true, features =
/// ["test-support"] }`.
fn features_turned_on(written: &str) -> Vec<String> {
    value_of(written, "features")
        .map(|value| strings_in(value.split(']').next().unwrap_or_default()))
        .unwrap_or_default()
}

/// What a manifest, shown as `shown`, breaks of the rule of the test support: one line per entry
/// of what is built (not a table of dev-dependencies) that turns on the feature `test-support` of a
/// crate of the workspace, and per feature the release reaches (`default`, followed through every
/// feature it turns on) that names `<crate>/test-support` or `<crate>?/test-support`. So no build
/// of the product holds what stands in for the product in the tests.
fn test_support_breaches(shown: &str, manifest: &str, root: &str) -> Vec<String> {
    let built = resolved(manifest, root).into_iter().filter(|dependency| {
        dependency.kind == Kind::Built && member_of(&dependency.krate).is_some()
    });
    let mut found: Vec<String> = Vec::new();
    let mut workspace_keys: Vec<String> = Vec::new();
    for dependency in built {
        workspace_keys.push(dependency.key.clone());
        if features_turned_on(&dependency.written)
            .iter()
            .any(|f| f == TEST_SUPPORT)
        {
            found.push(format!(
                "{shown}: `{}` turns on `{}/{TEST_SUPPORT}`, test support, which only a table of dev-dependencies turns on",
                dependency.entry, dependency.krate
            ));
        }
    }
    let features = features(manifest);
    let mut followed: Vec<&str> = Vec::new();
    let mut to_follow = vec![FEATURE_OF_THE_RELEASE];
    while let Some(feature) = to_follow.pop() {
        if followed.contains(&feature) {
            continue;
        }
        followed.push(feature);
        for turned_on in features.get(feature).into_iter().flatten() {
            let names_test_support = turned_on.split_once('/').is_some_and(|(key, named)| {
                named == TEST_SUPPORT
                    && workspace_keys
                        .iter()
                        .any(|k| k == key.trim_end_matches('?'))
            });
            if names_test_support {
                found.push(format!(
                    "{shown}: the feature `{feature}`, which the release turns on, turns on `{turned_on}`, test support, which no build of the product holds"
                ));
            }
            if !turned_on.contains([':', '/']) {
                to_follow.push(turned_on);
            }
        }
    }
    found
}

fn unquoted(text: &str) -> String {
    text.trim_matches(['"', '\'']).to_string()
}

fn is_shell(krate: &str) -> bool {
    SHELL_CRATES.contains(&krate) || SHELL_FAMILIES.iter().any(|f| krate.starts_with(f))
}

fn is_io(krate: &str) -> bool {
    IO_CRATES.contains(&krate)
}

/// The member a crate of the workspace is: `recipes` for `comptoir-recipes`.
fn member_of(krate: &str) -> Option<&str> {
    krate.strip_prefix("comptoir-")
}

/// Whether a crate is a store: an adapter of I/O of the workspace.
fn is_a_store(krate: &str) -> bool {
    member_of(krate).is_some_and(|member| IO_ADAPTERS.contains(&member))
}

/// Whether a crate is one of the workspace other than `member` itself: `comptoir-<member>`, or a
/// package named by its folder (`claude-api`).
fn is_another_crate_of_the_workspace(krate: &str, member: &str) -> bool {
    let named = member_of(krate).or(PACKAGES.contains(&krate).then_some(krate));
    named.is_some_and(|other| other != member)
}

/// Whether a crate is a context of the workspace other than `member`.
fn is_another_context(krate: &str, member: &str) -> bool {
    member_of(krate).is_some_and(|other| other != member && !NOT_CONTEXTS.contains(&other))
}

/// What the manifest of `member`, shown as `shown`, breaks: one line per entry, naming the
/// manifest and the entry. `root` is the manifest of the workspace, whose
/// `[workspace.dependencies]` a member's entry may inherit.
fn breaches(member: &str, shown: &str, manifest: &str, root: &str) -> Vec<String> {
    let pure = !IO_ADAPTERS.contains(&member);
    let context = !NOT_CONTEXTS.contains(&member) || TEST_CRATES.contains(&member);
    let package = PACKAGES.contains(&member);
    let mut found: Vec<String> = resolved(manifest, root)
        .into_iter()
        .filter_map(|dependency| {
            let why = if is_shell(&dependency.krate) {
                "a shell or a wire format, which only the app crate lists"
            } else if pure && is_io(&dependency.krate) {
                "a crate of I/O, which only an adapter lists"
            } else if pure && is_a_store(&dependency.krate) {
                "a store, which only the app crate composes"
            } else if context && is_another_context(&dependency.krate, member) {
                "another context, which only the app crate composes"
            } else if package && is_another_crate_of_the_workspace(&dependency.krate, member) {
                "a crate of the workspace, which a package serving any project does not list"
            } else {
                return None;
            };
            Some(format!(
                "{shown}: `{}` lists `{}`, {why}",
                dependency.entry, dependency.krate
            ))
        })
        .collect();
    found.extend(test_crate_breaches(shown, manifest, root, false));
    found
}

/// The features of chrono that read the clock of the machine: `now` (`Utc::now`) and `clock`
/// (`Local`, the time zone of the system, and `now`). Only the app crate names them.
const CLOCK_FEATURES: &[&str] = &["clock", "now"];

/// What reads the clock of the machine in a source: the time zone of the system, the instant and
/// the day now, and the time elapsed on the machine. Only the app crate's adapters name them.
const CLOCK_READS: &[&str] = &[
    "Local",
    "Local::today",
    "Utc::now",
    "Utc::today",
    "SystemTime::now",
    "UNIX_EPOCH.elapsed",
    "Instant::now",
    "Timestamp::now",
    "Zoned::now",
    "TimeZone::system",
];

/// The member that may list the tz database: the kernel, where an instant is read in a zone.
const MEMBER_OF_THE_TZ_DATABASE: &str = "kernel";

/// The crate that carries the tz database.
const TZ_DATABASE: &str = "jiff";

/// The features of jiff that read the clock or the zone of the system, or the zones of the
/// machine's files: `std` (`Timestamp::now`, `Zoned::now`), `tz-system`, and the tz databases
/// read from the system rather than bundled. Its default features turn them on.
const JIFF_CLOCK_FEATURES: &[&str] = &[
    "std",
    "tz-system",
    "tzdb-zoneinfo",
    "tzdb-concatenated",
    "tz-fat",
    "logging",
];

/// The crate that reads the name of the zone the system is set to: the app crate's alone.
const SYSTEM_ZONE: &str = "iana-time-zone";

/// What a manifest, shown as `shown`, breaks of the rule that the tz database is the kernel's
/// alone and reads no clock: one line per entry. `member` is the member under `crates/` the
/// manifest is, or none for the table `[workspace.dependencies]` of the root manifest, read alone
/// (`workspace_only`).
fn tz_breaches(
    shown: &str,
    manifest: &str,
    root: &str,
    member: Option<&str>,
    workspace_only: bool,
) -> Vec<String> {
    let listed: Vec<Dependency> = resolved(manifest, root)
        .into_iter()
        .filter(|dependency| !workspace_only || dependency.kind == Kind::Workspace)
        .collect();
    let mut found = Vec::new();
    for dependency in &listed {
        if dependency.krate == SYSTEM_ZONE {
            found.push(format!(
                "{shown}: `{}` lists {SYSTEM_ZONE}, which reads the zone of the system: only the app crate lists it",
                dependency.entry
            ));
        }
        if dependency.krate != TZ_DATABASE {
            continue;
        }
        if member.is_some_and(|member| member != MEMBER_OF_THE_TZ_DATABASE) {
            found.push(format!(
                "{shown}: `{}` lists {TZ_DATABASE}, the tz database: only the kernel lists it",
                dependency.entry
            ));
        }
        for feature in features_named(&dependency.written) {
            if JIFF_CLOCK_FEATURES.contains(&feature.as_str()) {
                found.push(format!(
                    "{shown}: `{}` names the feature `{feature}` of {TZ_DATABASE}, which reads the clock or the zones of the machine: the kernel reads the bundled tz database alone",
                    dependency.entry
                ));
            }
        }
        if !dependency.inherited && !without_default_features(&dependency.written) {
            found.push(format!(
                "{shown}: `{}` lists {TZ_DATABASE} with its default features, which read the clock and the zone of the system",
                dependency.entry
            ));
        }
    }
    if workspace_only {
        return found;
    }
    let mut features: Vec<(String, Vec<String>)> = features(manifest).into_iter().collect();
    features.sort();
    for (feature, turned_on) in features {
        for one in turned_on {
            let Some((krate, jiff_feature)) = one.split_once('/') else {
                continue;
            };
            let names_jiff = listed.iter().any(|dependency| {
                dependency.krate == TZ_DATABASE && dependency.key == krate.trim_end_matches('?')
            });
            if names_jiff && JIFF_CLOCK_FEATURES.contains(&jiff_feature) {
                found.push(format!(
                    "{shown}: the feature `{feature}` turns on `{one}`, which reads the clock or the zones of the machine: the kernel reads the bundled tz database alone"
                ));
            }
        }
    }
    found
}

/// The features a dependency's value names: `["alloc"]` in `{ workspace = true, features =
/// ["alloc"] }`, on one line or several.
fn features_named(written: &str) -> Vec<String> {
    let Some(value) = value_of(written, "features").filter(|v| v.starts_with('[')) else {
        return Vec::new();
    };
    let end = outside_strings(value)
        .into_iter()
        .find(|&(_, c)| c == ']')
        .map_or(value.len(), |(at, _)| at);
    strings_in(&value[..end])
}

/// Whether a dependency's value turns its default features off.
fn without_default_features(written: &str) -> bool {
    ["default-features", "default_features"]
        .iter()
        .any(|name| value_of(written, name).is_some_and(|value| value.starts_with("false")))
}

/// What a manifest, shown as `shown`, breaks of the rule that only the app crate reads the clock of
/// the machine: one line per entry that turns on a feature of chrono that reads it, in a
/// dependency table, through chrono's default features, or in a feature of the manifest
/// (`chrono/clock`). Cargo unifies the features of a crate across one build, so a crate under
/// `crates/` would compile with them all the same: the sources are read too (`clock_reads`).
/// `workspace_only` reads only the table `[workspace.dependencies]`, which the members inherit:
/// the root manifest is the app crate's, which names `clock` in its own table.
fn clock_breaches(shown: &str, manifest: &str, root: &str, workspace_only: bool) -> Vec<String> {
    let chrono: Vec<Dependency> = resolved(manifest, root)
        .into_iter()
        .filter(|dependency| dependency.krate == "chrono")
        .filter(|dependency| !workspace_only || dependency.kind == Kind::Workspace)
        .collect();
    let mut found = Vec::new();
    for dependency in &chrono {
        for feature in features_named(&dependency.written) {
            if CLOCK_FEATURES.contains(&feature.as_str()) {
                found.push(format!(
                    "{shown}: `{}` names the feature `{feature}` of chrono, which reads the clock of the machine: only the app crate names it",
                    dependency.entry
                ));
            }
        }
        if !dependency.inherited && !without_default_features(&dependency.written) {
            found.push(format!(
                "{shown}: `{}` lists chrono with its default features, which turn on `clock`: only the app crate reads the clock of the machine",
                dependency.entry
            ));
        }
    }
    if workspace_only {
        return found;
    }
    let mut features: Vec<(String, Vec<String>)> = features(manifest).into_iter().collect();
    features.sort();
    for (feature, turned_on) in features {
        for one in turned_on {
            let Some((krate, chrono_feature)) = one.split_once('/') else {
                continue;
            };
            let names_chrono = chrono
                .iter()
                .any(|dependency| dependency.key == krate.trim_end_matches('?'));
            if names_chrono && CLOCK_FEATURES.contains(&chrono_feature) {
                found.push(format!(
                    "{shown}: the feature `{feature}` turns on `{one}`, which reads the clock of the machine: only the app crate names it"
                ));
            }
        }
    }
    found
}

/// The code of a source without its comments and its literals: each character of a comment
/// (`//`, `/* */`, nested), of a string (normal, byte, raw `r#"…"#`), or of a character literal
/// (`'"'`, `'\''`) is a space, each end of line kept, so that the lines keep their numbers and
/// a label, a comment or a quote never hides or fakes a read. A lifetime (`'a`) is code.
fn code_without_literals(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut code = String::with_capacity(source.len());
    let blank = |code: &mut String, c: char| code.push(if c == '\n' { '\n' } else { ' ' });
    let is_identifier = |c: char| c.is_alphanumeric() || c == '_';
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        let before = at.checked_sub(1).map(|b| chars[b]);
        // The end of the literal or comment that starts here, exclusive, if one does.
        let end = if c == '/' && next == Some('/') {
            Some(
                (at..chars.len())
                    .find(|&e| chars[e] == '\n')
                    .unwrap_or(chars.len()),
            )
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            let mut e = at;
            loop {
                match (chars.get(e), chars.get(e + 1)) {
                    (Some('/'), Some('*')) => {
                        depth += 1;
                        e += 2;
                    }
                    (Some('*'), Some('/')) => {
                        depth -= 1;
                        e += 2;
                        if depth == 0 {
                            break Some(e);
                        }
                    }
                    (Some(_), _) => e += 1,
                    (None, _) => break Some(chars.len()),
                }
            }
        } else if c == 'r'
            && !before.is_some_and(|b| is_identifier(b) && b != 'b')
            && matches!(next, Some('"' | '#'))
        {
            let hashes = chars[at + 1..].iter().take_while(|&&h| h == '#').count();
            if chars.get(at + 1 + hashes) == Some(&'"') {
                let mut e = at + 2 + hashes;
                loop {
                    if e >= chars.len() {
                        break Some(chars.len());
                    }
                    let closes = chars[e] == '"'
                        && chars[e + 1..]
                            .iter()
                            .take(hashes)
                            .filter(|&&h| h == '#')
                            .count()
                            == hashes;
                    if closes {
                        break Some(e + 1 + hashes);
                    }
                    e += 1;
                }
            } else {
                None
            }
        } else if c == '"' {
            let mut e = at + 1;
            while e < chars.len() && chars[e] != '"' {
                e += if chars[e] == '\\' { 2 } else { 1 };
            }
            Some((e + 1).min(chars.len()))
        } else if c == '\'' && next == Some('\\') {
            let close = (at + 3..chars.len()).find(|&e| chars[e] == '\'');
            Some(close.map_or(chars.len(), |e| e + 1))
        } else if c == '\'' && chars.get(at + 2) == Some(&'\'') {
            Some(at + 3)
        } else {
            None
        };
        match end {
            Some(end) => {
                for &literal in &chars[at..end] {
                    blank(&mut code, literal);
                }
                at = end;
            }
            None => {
                code.push(c);
                at += 1;
            }
        }
    }
    code
}

/// Whether the code names a word: `Local` in `chrono::Local::now()`, not in `LocalKey` nor in
/// `my_Local`.
fn names(code: &str, word: &str) -> bool {
    let is_identifier = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(word).any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + word.len()..].chars().next();
        !before.is_some_and(is_identifier) && !after.is_some_and(is_identifier)
    })
}

/// What a source, shown as `shown`, reads of the clock of the machine: one line per read a line of
/// code names, with its number. Comments and literals are not code.
fn clock_reads(shown: &str, source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let code = code_without_literals(source);
    for (number, line) in code.lines().enumerate() {
        for read in CLOCK_READS {
            if names(line, read) {
                found.push(format!(
                    "{shown}:{}: names `{read}`, which reads the clock of the machine: only the app crate's adapters do",
                    number + 1
                ));
            }
        }
    }
    found
}

/// Every Rust source under a folder, sorted.
fn sources_under(folder: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| entry.expect("an entry of a folder").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            found.extend(sources_under(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found
}

#[test]
fn no_member_reads_the_clock_of_the_machine() {
    let root_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let root = std::fs::read_to_string(&root_path)
        .unwrap_or_else(|e| panic!("{}: {e}", root_path.display()));
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates");
    let mut found = clock_breaches("src-tauri/Cargo.toml", &root, &root, true);
    found.extend(tz_breaches(
        "src-tauri/Cargo.toml",
        &root,
        &root,
        None,
        true,
    ));
    let mut sources = 0;
    for path in sources_under(&crates) {
        let source =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let relative = path.strip_prefix(&crates).unwrap_or(&path);
        found.extend(clock_reads(
            &format!("src-tauri/crates/{}", relative.display()),
            &source,
        ));
        sources += 1;
    }
    for entry in std::fs::read_dir(&crates).unwrap_or_else(|e| panic!("{}: {e}", crates.display()))
    {
        let path = entry.expect("a member of crates/").path();
        let manifest_path = path.join("Cargo.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let member = path.file_name().unwrap_or_default().to_string_lossy();
        let manifest = std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("{}: {e}", manifest_path.display()));
        let shown = format!("src-tauri/crates/{member}/Cargo.toml");
        found.extend(clock_breaches(&shown, &manifest, &root, false));
        found.extend(tz_breaches(&shown, &manifest, &root, Some(&member), false));
    }
    assert!(sources > 0, "the scan reads no source under crates/");
    assert!(
        found.is_empty(),
        "a crate under crates/ reads the clock of the machine:\n{}",
        found.join("\n")
    );
}

/// AC4 of CPT-06.13.
#[test]
fn a_manifest_under_crates_that_names_the_clock_of_chrono_fails_naming_it() {
    // Example manifests, written for the test: the workspace without the default features of
    // chrono, as it is, and members that turn on what reads the clock in each way they can.
    let root =
        "[workspace.dependencies]\nchrono = { version = \"=0.4.45\", default-features = false }\n";
    let member = |rest: &str| format!("[package]\nname = \"comptoir-kernel\"\n\n{rest}\n");
    let breaches_of =
        |manifest: &str| clock_breaches("crates/kernel/Cargo.toml", manifest, root, false);

    assert!(
        breaches_of(&member(
            "[dependencies]\nchrono = { workspace = true, features = [\"alloc\"] }"
        ))
        .is_empty()
    );
    assert_eq!(
        breaches_of(&member(
            "[dependencies]\nchrono = { workspace = true, features = [\"clock\"] }"
        )),
        [
            "crates/kernel/Cargo.toml: `[dependencies] chrono = { workspace = true, features = [\"clock\"] }` names the feature `clock` of chrono, which reads the clock of the machine: only the app crate names it"
        ]
    );
    assert_eq!(
        breaches_of(&member(
            "[dev-dependencies.chrono]\nworkspace = true\nfeatures = [\n    \"alloc\",\n    \"now\",\n]"
        )),
        [
            "crates/kernel/Cargo.toml: `[dev-dependencies.chrono] workspace = true` names the feature `now` of chrono, which reads the clock of the machine: only the app crate names it"
        ]
    );
    assert_eq!(
        breaches_of(&member(
            "[dependencies]\ntime = { package = \"chrono\", version = \"0.4\" }"
        )),
        [
            "crates/kernel/Cargo.toml: `[dependencies] time = { package = \"chrono\", version = \"0.4\" }` lists chrono with its default features, which turn on `clock`: only the app crate reads the clock of the machine"
        ]
    );
    assert_eq!(
        breaches_of(&member(
            "[features]\nlocal = [\"chrono/clock\"]\n\n[dependencies]\nchrono = { workspace = true }"
        )),
        [
            "crates/kernel/Cargo.toml: the feature `local` turns on `chrono/clock`, which reads the clock of the machine: only the app crate names it"
        ]
    );
    let workspace_with_clock = "[workspace.dependencies]\nchrono = { version = \"=0.4.45\", default-features = false, features = [\"clock\"] }\n\n[dependencies]\nchrono = { workspace = true, features = [\"clock\"] }\n";
    assert_eq!(
        clock_breaches(
            "Cargo.toml",
            workspace_with_clock,
            workspace_with_clock,
            true
        ),
        [
            "Cargo.toml: `[workspace.dependencies] chrono = { version = \"=0.4.45\", default-features = false, features = [\"clock\"] }` names the feature `clock` of chrono, which reads the clock of the machine: only the app crate names it"
        ]
    );
}

/// AC4 of CPT-06.13.
#[test]
fn a_source_under_crates_that_names_the_clock_of_the_machine_fails_naming_it_and_its_line() {
    // An example source, written for the test: a read on each line but the last ones, whose
    // labels, comments and literals name a read without reading it.
    let source = r##"use chrono::{Local, Utc};
let now = Utc::now();
let day = Utc::today();
let there = Local::today();
let then = std::time::SystemTime::now();
let elapsed = UNIX_EPOCH.elapsed();
let started = std::time::Instant::now();
let quote = '"'; let late = Utc::now();
let raw = r#"a " quote"#; let raw_late = Instant::now();
let escaped = '\''; let escaped_late = SystemTime::now();
let escaped_quote = '\"'; let quote_late = Utc::now(); let after = "x";
let label = "Local de stockage"; // Utc::now() in a comment
let raw_label = r#"Local "Utc::now" "#; let bytes = b"Instant::now"; let raw_bytes = br"Local";
/* Local::today(), in a block /* nested */ Utc::now() */ let key: LocalKey = my_Local;
fn kept<'a>(text: &'a str) -> &'a str { text }
"##;
    let said = |line: usize, read: &str| {
        format!(
            "crates/kernel/src/example.rs:{line}: names `{read}`, which reads the clock of the machine: only the app crate's adapters do"
        )
    };
    assert_eq!(
        clock_reads("crates/kernel/src/example.rs", source),
        [
            said(1, "Local"),
            said(2, "Utc::now"),
            said(3, "Utc::today"),
            said(4, "Local"),
            said(4, "Local::today"),
            said(5, "SystemTime::now"),
            said(6, "UNIX_EPOCH.elapsed"),
            said(7, "Instant::now"),
            said(8, "Utc::now"),
            said(9, "Instant::now"),
            said(10, "SystemTime::now"),
            said(11, "Utc::now"),
        ]
    );
}

/// AC5 of CPT-12.5.
#[test]
fn the_tz_database_is_the_kernel_s_alone_and_a_member_that_reads_the_clock_through_it_fails_naming_it()
 {
    // Example manifests, written for the test: the workspace's jiff, as it is, a kernel that lists
    // it so, and members that read the clock or the system's zone through it in each way they can.
    let root = "[workspace.dependencies]\njiff = { version = \"=1.1.0\", default-features = false, features = [\"alloc\", \"tzdb-bundle-always\"] }\n";
    let member =
        |name: &str, rest: &str| format!("[package]\nname = \"comptoir-{name}\"\n\n{rest}\n");
    let kernel = |rest: &str| {
        tz_breaches(
            "crates/kernel/Cargo.toml",
            &member("kernel", rest),
            root,
            Some("kernel"),
            false,
        )
    };

    assert_eq!(
        tz_breaches("Cargo.toml", root, root, None, true),
        Vec::<String>::new()
    );
    assert_eq!(
        kernel("[dependencies]\njiff = { workspace = true }"),
        Vec::<String>::new()
    );
    assert_eq!(
        tz_breaches(
            "crates/purchasing/Cargo.toml",
            &member("purchasing", "[dependencies]\njiff = { workspace = true }"),
            root,
            Some("purchasing"),
            false,
        ),
        [
            "crates/purchasing/Cargo.toml: `[dependencies] jiff = { workspace = true }` lists jiff, the tz database: only the kernel lists it"
        ]
    );
    assert_eq!(
        kernel("[dependencies]\njiff = { workspace = true, features = [\"std\"] }"),
        [
            "crates/kernel/Cargo.toml: `[dependencies] jiff = { workspace = true, features = [\"std\"] }` names the feature `std` of jiff, which reads the clock or the zones of the machine: the kernel reads the bundled tz database alone"
        ]
    );
    assert_eq!(
        kernel("[dependencies]\ntz = { package = \"jiff\", version = \"1\" }"),
        [
            "crates/kernel/Cargo.toml: `[dependencies] tz = { package = \"jiff\", version = \"1\" }` lists jiff with its default features, which read the clock and the zone of the system"
        ]
    );
    assert_eq!(
        kernel(
            "[features]\nsystem = [\"jiff/tz-system\"]\n\n[dependencies]\njiff = { workspace = true }"
        ),
        [
            "crates/kernel/Cargo.toml: the feature `system` turns on `jiff/tz-system`, which reads the clock or the zones of the machine: the kernel reads the bundled tz database alone"
        ]
    );
    assert_eq!(
        kernel("[dependencies]\niana-time-zone = \"0.1\""),
        [
            "crates/kernel/Cargo.toml: `[dependencies] iana-time-zone = \"0.1\"` lists iana-time-zone, which reads the zone of the system: only the app crate lists it"
        ]
    );
    let workspace_with_std = "[workspace.dependencies]\njiff = { version = \"=1.1.0\", default-features = false, features = [\"std\"] }\n";
    assert_eq!(
        tz_breaches(
            "Cargo.toml",
            workspace_with_std,
            workspace_with_std,
            None,
            true
        ),
        [
            "Cargo.toml: `[workspace.dependencies] jiff = { version = \"=1.1.0\", default-features = false, features = [\"std\"] }` names the feature `std` of jiff, which reads the clock or the zones of the machine: the kernel reads the bundled tz database alone"
        ]
    );
    let source = "let now = jiff::Timestamp::now();\nlet here = jiff::Zoned::now();\nlet zone = TimeZone::system();\nlet paris = TimeZone::get(\"Europe/Paris\");\n";
    let said = |line: usize, read: &str| {
        format!(
            "crates/kernel/src/time_zone.rs:{line}: names `{read}`, which reads the clock of the machine: only the app crate's adapters do"
        )
    };
    assert_eq!(
        clock_reads("crates/kernel/src/time_zone.rs", source),
        [
            said(1, "Timestamp::now"),
            said(2, "Zoned::now"),
            said(3, "TimeZone::system"),
        ]
    );
}

#[test]
fn no_member_lists_what_its_layer_must_not_name() {
    let root_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let root = std::fs::read_to_string(&root_path)
        .unwrap_or_else(|e| panic!("{}: {e}", root_path.display()));
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates");
    let mut members: Vec<_> = std::fs::read_dir(&crates)
        .unwrap_or_else(|e| panic!("{}: {e}", crates.display()))
        .map(|entry| entry.expect("a member of crates/").path())
        .filter(|path| path.join("Cargo.toml").is_file())
        .collect();
    members.sort();
    let mut found = Vec::new();
    let mut read = Vec::new();
    for path in &members {
        let member = path.file_name().unwrap_or_default().to_string_lossy();
        let manifest_path = path.join("Cargo.toml");
        let manifest = std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("{}: {e}", manifest_path.display()));
        let shown = format!("src-tauri/crates/{member}/Cargo.toml");
        read.extend(dependencies(&manifest).into_iter().map(|d| d.krate));
        found.extend(breaches(&member, &shown, &manifest, &root));
        found.extend(test_support_breaches(&shown, &manifest, &root));
    }
    found.extend(test_support_breaches("src-tauri/Cargo.toml", &root, &root));
    found.extend(test_crate_breaches(
        "src-tauri/Cargo.toml",
        &root,
        &root,
        true,
    ));
    assert!(
        read.iter().any(|krate| krate == "chrono"),
        "the scan reads no dependency of the kernel: {read:?}"
    );
    assert!(
        found.is_empty(),
        "a manifest breaks the dependency rule:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_build_that_turns_on_the_test_support_of_a_crate_of_the_workspace_fails_naming_the_entry() {
    // Example manifests, written for the test: an adapter that turns on the test support of a
    // context for its code and its build, through a feature of the release and through a weak one
    // it reaches, beside the test support its tests and a feature of development turn on, as they
    // may.
    let root = "[workspace.dependencies]\ncomptoir-purchasing = { path = \"crates/purchasing\" }\n";
    let manifest = "[package]\nname = \"comptoir-sqlite\"\n\n[features]\ndefault = [\"stores\"]\nstores = [\"comptoir-purchasing?/test-support\"]\ntest-support = [\"comptoir-journal/test-support\"]\n\n[dependencies]\ncomptoir-purchasing = { workspace = true, features = [\"test-support\"] }\ncomptoir-journal = { workspace = true }\nother = { version = \"1\", features = [\"test-support\"] }\n\n[build-dependencies.comptoir-kernel]\nworkspace = true\nfeatures = [\"test-support\"]\n\n[dev-dependencies]\ncomptoir-purchasing = { workspace = true, features = [\"test-support\"] }\n";
    assert_eq!(
        test_support_breaches("crates/sqlite/Cargo.toml", manifest, root),
        [
            "crates/sqlite/Cargo.toml: `[dependencies] comptoir-purchasing = { workspace = true, features = [\"test-support\"] }` turns on `comptoir-purchasing/test-support`, test support, which only a table of dev-dependencies turns on",
            "crates/sqlite/Cargo.toml: `[build-dependencies.comptoir-kernel] workspace = true` turns on `comptoir-kernel/test-support`, test support, which only a table of dev-dependencies turns on",
            "crates/sqlite/Cargo.toml: the feature `stores`, which the release turns on, turns on `comptoir-purchasing?/test-support`, test support, which no build of the product holds",
        ]
    );
}

#[test]
fn a_member_that_lists_a_shell_or_a_wire_format_fails_naming_the_manifest_and_the_entry() {
    // An example manifest, written for the test.
    let manifest = "[package]\nname = \"comptoir-kernel\"\n\n[dependencies]\nchrono = { workspace = true }\ntauri = \"2\"\n";
    assert_eq!(
        breaches("kernel", "crates/kernel/Cargo.toml", manifest, ""),
        [
            "crates/kernel/Cargo.toml: `[dependencies] tauri = \"2\"` lists `tauri`, a shell or a wire format, which only the app crate lists"
        ]
    );
}

#[test]
fn a_pure_member_that_lists_a_crate_of_io_fails_naming_the_manifest_and_the_entry() {
    // An example manifest, written for the test.
    let manifest = "[package]\nname = \"comptoir-recipes\"\n\n[dev-dependencies]\nsqlx = { workspace = true }\n";
    assert_eq!(
        breaches("recipes", "crates/recipes/Cargo.toml", manifest, ""),
        [
            "crates/recipes/Cargo.toml: `[dev-dependencies] sqlx = { workspace = true }` lists `sqlx`, a crate of I/O, which only an adapter lists"
        ]
    );
}

#[test]
fn a_member_that_inherits_a_renamed_crate_from_the_workspace_fails_naming_its_entry() {
    // Example manifests, written for the test: the workspace renames two crates, and a member
    // inherits them under their new names.
    let root = "[workspace.dependencies]\nshell = { package = \"tauri\", version = \"2\" }\nnet = { version = \"1\", package = 'tokio' }\n";
    let manifest = "[package]\nname = \"comptoir-recipes\"\n\n[dependencies]\nshell.workspace = true\n\n[dependencies.net]\nworkspace = true\n";
    assert_eq!(
        breaches("recipes", "crates/recipes/Cargo.toml", manifest, root),
        [
            "crates/recipes/Cargo.toml: `[dependencies] shell.workspace = true` lists `tauri`, a shell or a wire format, which only the app crate lists",
            "crates/recipes/Cargo.toml: `[dependencies.net] workspace = true` lists `tokio`, a crate of I/O, which only an adapter lists",
        ]
    );
}

#[test]
fn a_context_that_lists_a_store_or_another_context_fails_naming_the_manifest_and_the_entry() {
    // An example manifest, written for the test: a context that lists a store and another context,
    // beside the kernel and itself, which it may list.
    let root = "[workspace.dependencies]\nstore = { package = \"comptoir-sqlite\", path = \"crates/sqlite\" }\n";
    let manifest = "[package]\nname = \"comptoir-recipes\"\n\n[dependencies]\ncomptoir-kernel = { workspace = true }\ncomptoir-purchasing = { workspace = true }\n\n[dev-dependencies]\ncomptoir-recipes = { path = \".\" }\nstore.workspace = true\n";
    assert_eq!(
        breaches("recipes", "crates/recipes/Cargo.toml", manifest, root),
        [
            "crates/recipes/Cargo.toml: `[dependencies] comptoir-purchasing = { workspace = true }` lists `comptoir-purchasing`, another context, which only the app crate composes",
            "crates/recipes/Cargo.toml: `[dev-dependencies] store.workspace = true` lists `comptoir-sqlite`, a store, which only the app crate composes",
        ]
    );
    assert!(breaches("sqlite", "crates/sqlite/Cargo.toml", manifest, root).is_empty());
}

#[test]
fn a_kernel_or_a_journal_that_lists_a_store_fails_naming_the_manifest_and_the_entry() {
    // Example manifests, written for the test: the kernel and the journal list a store, for their
    // tests and for their code, which the compiler allows (a cycle through dev-dependencies, a
    // crate the store does not list). An adapter lists itself, as it may.
    let root = "[workspace.dependencies]\nstore = { package = \"comptoir-sqlite\", path = \"crates/sqlite\" }\n";
    let kernel = "[package]\nname = \"comptoir-kernel\"\n\n[dependencies]\nchrono = { workspace = true }\n\n[dev-dependencies]\ncomptoir-sqlite = { workspace = true }\n";
    let journal = "[package]\nname = \"comptoir-journal\"\n\n[dependencies]\ncomptoir-kernel = { workspace = true }\nstore.workspace = true\n";
    assert_eq!(
        breaches("kernel", "crates/kernel/Cargo.toml", kernel, root),
        [
            "crates/kernel/Cargo.toml: `[dev-dependencies] comptoir-sqlite = { workspace = true }` lists `comptoir-sqlite`, a store, which only the app crate composes"
        ]
    );
    assert_eq!(
        breaches("journal", "crates/journal/Cargo.toml", journal, root),
        [
            "crates/journal/Cargo.toml: `[dependencies] store.workspace = true` lists `comptoir-sqlite`, a store, which only the app crate composes"
        ]
    );
    assert!(breaches("sqlite", "crates/sqlite/Cargo.toml", kernel, root).is_empty());
}

#[test]
fn a_context_added_later_is_held_to_the_rule_of_the_contexts() {
    // An example manifest, written for the test: a member no list names, which lists a context, the
    // kernel and the journal.
    let manifest = "[package]\nname = \"comptoir-forecast\"\n\n[dependencies]\ncomptoir-kernel = { workspace = true }\ncomptoir-journal = { workspace = true }\ncomptoir-recipes = { workspace = true }\n";
    assert_eq!(
        breaches("forecast", "crates/forecast/Cargo.toml", manifest, ""),
        [
            "crates/forecast/Cargo.toml: `[dependencies] comptoir-recipes = { workspace = true }` lists `comptoir-recipes`, another context, which only the app crate composes"
        ]
    );
}

/// CPT-27.26: the PDF engine is a package serving any project: its manifest lists no context, no
/// store and no other crate of the workspace, nor a crate of I/O.
#[test]
fn the_pdf_engine_is_a_package_that_lists_no_context_and_no_store() {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/typeset/Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("{}: {e}", manifest_path.display()));
    let root = "[workspace.dependencies]\nstore = { path = \"crates/sqlite\", package = \"comptoir-sqlite\" }\n";
    // The real manifest, then the same listing a context, a store, the kernel, another package
    // and a crate of I/O, written for the test.
    let listing = format!(
        "{manifest}\n[target.'cfg(unix)'.dependencies]\ncomptoir-recipes = {{ workspace = true }}\nstore.workspace = true\ncomptoir-kernel = {{ workspace = true }}\nclaude-api = {{ workspace = true }}\ntokio = {{ workspace = true }}\n"
    );

    assert!(PACKAGES.contains(&"typeset"));
    assert_eq!(
        breaches("typeset", "crates/typeset/Cargo.toml", &manifest, ""),
        Vec::<String>::new()
    );
    assert_eq!(
        breaches("typeset", "crates/typeset/Cargo.toml", &listing, root),
        [
            "crates/typeset/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-recipes = { workspace = true }` lists `comptoir-recipes`, a crate of the workspace, which a package serving any project does not list",
            "crates/typeset/Cargo.toml: `[target.'cfg(unix)'.dependencies] store.workspace = true` lists `comptoir-sqlite`, a store, which only the app crate composes",
            "crates/typeset/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-kernel = { workspace = true }` lists `comptoir-kernel`, a crate of the workspace, which a package serving any project does not list",
            "crates/typeset/Cargo.toml: `[target.'cfg(unix)'.dependencies] claude-api = { workspace = true }` lists `claude-api`, a crate of the workspace, which a package serving any project does not list",
            "crates/typeset/Cargo.toml: `[target.'cfg(unix)'.dependencies] tokio = { workspace = true }` lists `tokio`, a crate of I/O, which only an adapter lists",
        ]
    );
    // A package may list itself, for its tests.
    let itself = "[package]\nname = \"comptoir-typeset\"\n\n[dev-dependencies]\ncomptoir-typeset = { path = \".\" }\n";
    assert!(breaches("typeset", "crates/typeset/Cargo.toml", itself, "").is_empty());
}

/// The workbook (CPT-27.15) is a package serving any project: it lists no context, no store and no
/// other crate of the workspace, nor a crate of I/O.
#[test]
fn the_workbook_is_a_package_that_lists_no_context_and_no_store() {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/workbook/Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("{}: {e}", manifest_path.display()));
    let listing = format!(
        "{manifest}\n[dependencies.forecast]\npackage = \"comptoir-forecast\"\nworkspace = true\n\n[target.'cfg(unix)'.dependencies]\ncomptoir-sqlite = {{ workspace = true }}\ntokio = {{ workspace = true }}\n"
    );

    assert!(PACKAGES.contains(&"workbook"));
    assert_eq!(
        breaches("workbook", "crates/workbook/Cargo.toml", &manifest, ""),
        Vec::<String>::new()
    );
    assert_eq!(
        breaches("workbook", "crates/workbook/Cargo.toml", &listing, ""),
        [
            "crates/workbook/Cargo.toml: `[dependencies.forecast] package = \"comptoir-forecast\" workspace = true` lists `comptoir-forecast`, a crate of the workspace, which a package serving any project does not list",
            "crates/workbook/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-sqlite = { workspace = true }` lists `comptoir-sqlite`, a store, which only the app crate composes",
            "crates/workbook/Cargo.toml: `[target.'cfg(unix)'.dependencies] tokio = { workspace = true }` lists `tokio`, a crate of I/O, which only an adapter lists",
        ]
    );
}

/// The extensions of a font file.
const FONT_EXTENSIONS: &[&str] = &["ttf", "otf", "ttc", "woff", "woff2"];

/// The folders the scan of the fonts does not enter: what is built, installed or kept by git.
const FOLDERS_NOT_SCANNED: &[&str] = &["node_modules", "target", ".git", "dist", ".claude"];

/// Whether a folder holds the licence of its fonts: `OFL.txt`, or a file whose name starts with
/// `LICENSE`.
fn holds_a_licence(folder: &Path) -> bool {
    std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| entry.expect("an entry of a folder").file_name())
        .any(|name| {
            let name = name.to_string_lossy();
            name == "OFL.txt" || name.starts_with("LICENSE")
        })
}

/// The fonts under `folder` and how many there are, those without a licence beside them named
/// from `folder`.
fn fonts_without_licence(folder: &Path, shown: &str) -> (usize, Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| entry.expect("an entry of a folder").path())
        .collect();
    entries.sort();
    let (mut fonts, mut found) = (0, Vec::new());
    for path in entries {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if path.is_dir() {
            if !FOLDERS_NOT_SCANNED.contains(&name.as_str()) {
                let (more, without) = fonts_without_licence(&path, &format!("{shown}{name}/"));
                fonts += more;
                found.extend(without);
            }
        } else if path.extension().is_some_and(|extension| {
            FONT_EXTENSIONS.contains(&&*extension.to_string_lossy().to_lowercase())
        }) {
            fonts += 1;
            if !holds_a_licence(folder) {
                found.push(format!(
                    "{shown}{name}: no licence beside it (OFL.txt or LICENSE)"
                ));
            }
        }
    }
    (fonts, found)
}

/// CPT-27.26: every font of the repository sits beside its licence.
#[test]
fn every_font_of_the_repository_sits_beside_its_licence() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (fonts, found) = fonts_without_licence(&repository, "");
    assert!(
        fonts >= 5,
        "the scan finds {fonts} fonts, fewer than the PDF engine embeds"
    );
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn a_font_without_its_licence_fails_naming_it() {
    // Example folders, written for the test: a face beside its licence, one alone.
    let folder = tempfile::tempdir().expect("a temporary folder");
    let with = folder.path().join("with");
    let alone = folder.path().join("alone");
    std::fs::create_dir_all(&with).expect("a folder");
    std::fs::create_dir_all(&alone).expect("a folder");
    std::fs::write(with.join("Example-Regular.ttf"), b"").expect("a file");
    std::fs::write(with.join("OFL.txt"), b"").expect("a file");
    std::fs::write(alone.join("Example-Bold.OTF"), b"").expect("a file");

    assert_eq!(
        fonts_without_licence(folder.path(), ""),
        (
            2,
            vec!["alone/Example-Bold.OTF: no licence beside it (OFL.txt or LICENSE)".to_string()]
        )
    );
}

/// CPT-16.2: the requests are a context, so their crate lists no other context and no store: the
/// operations a request asks are composed by the app crate.
#[test]
fn the_requests_are_a_context_held_to_its_rule() {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/requests/Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("{}: {e}", manifest_path.display()));
    let root = "[workspace.dependencies]\nstore = { path = \"crates/sqlite\", package = \"comptoir-sqlite\" }\n";
    // The real manifest, then the same listing a context and a store, written for the test.
    let listing = format!(
        "{manifest}\n[target.'cfg(unix)'.dependencies]\ncomptoir-recipes = {{ workspace = true }}\nstore.workspace = true\n"
    );

    assert!(!NOT_CONTEXTS.contains(&"requests"));
    assert_eq!(
        breaches("requests", "crates/requests/Cargo.toml", &manifest, ""),
        Vec::<String>::new()
    );
    assert_eq!(
        breaches("requests", "crates/requests/Cargo.toml", &listing, root),
        [
            "crates/requests/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-recipes = { workspace = true }` lists `comptoir-recipes`, another context, which only the app crate composes",
            "crates/requests/Cargo.toml: `[target.'cfg(unix)'.dependencies] store.workspace = true` lists `comptoir-sqlite`, a store, which only the app crate composes"
        ]
    );
}

/// CPT-27.1: the forecast is a context, so its crate lists no other context and no store: what it
/// reads of Profitability comes through ports the app crate composes.
#[test]
fn the_forecast_is_a_context_held_to_its_rule() {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/forecast/Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("{}: {e}", manifest_path.display()));
    let root = "[workspace.dependencies]\nstore = { path = \"crates/sqlite\", package = \"comptoir-sqlite\" }\n";
    // The real manifest, then the same listing a context and a store, written for the test.
    let listing = format!(
        "{manifest}\n[target.'cfg(unix)'.dependencies]\ncomptoir-profitability = {{ workspace = true }}\nstore.workspace = true\n"
    );

    assert!(!NOT_CONTEXTS.contains(&"forecast"));
    assert_eq!(
        breaches("forecast", "crates/forecast/Cargo.toml", &manifest, ""),
        Vec::<String>::new()
    );
    assert_eq!(
        breaches("forecast", "crates/forecast/Cargo.toml", &listing, root),
        [
            "crates/forecast/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-profitability = { workspace = true }` lists `comptoir-profitability`, another context, which only the app crate composes",
            "crates/forecast/Cargo.toml: `[target.'cfg(unix)'.dependencies] store.workspace = true` lists `comptoir-sqlite`, a store, which only the app crate composes"
        ]
    );
}

/// CPT-26.5 AC5: labelling is a context, so its crate lists no other context and no store: what it
/// reads of Recipes and Purchasing comes through ports the app crate composes.
#[test]
fn cpt_26_5_ac5_labelling_is_a_context_that_lists_no_other_context_and_no_store() {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/labelling/Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("{}: {e}", manifest_path.display()));
    // The real manifest, then the same listing two contexts and a store, written for the test.
    let listing = format!(
        "{manifest}\n[target.'cfg(unix)'.dependencies]\ncomptoir-recipes = {{ workspace = true }}\ncomptoir-purchasing = {{ workspace = true }}\ncomptoir-sqlite = {{ workspace = true }}\n"
    );

    assert!(!NOT_CONTEXTS.contains(&"labelling"));
    assert_eq!(
        breaches("labelling", "crates/labelling/Cargo.toml", &manifest, ""),
        Vec::<String>::new()
    );
    assert_eq!(
        breaches("labelling", "crates/labelling/Cargo.toml", &listing, ""),
        [
            "crates/labelling/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-recipes = { workspace = true }` lists `comptoir-recipes`, another context, which only the app crate composes",
            "crates/labelling/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-purchasing = { workspace = true }` lists `comptoir-purchasing`, another context, which only the app crate composes",
            "crates/labelling/Cargo.toml: `[target.'cfg(unix)'.dependencies] comptoir-sqlite = { workspace = true }` lists `comptoir-sqlite`, a store, which only the app crate composes"
        ]
    );
}

#[test]
fn every_crate_the_rule_names_is_refused() {
    for krate in SHELL_CRATES
        .iter()
        .chain(&["tauri-plugin-opener", "specta-typescript"])
    {
        assert!(is_shell(krate), "{krate} is not refused");
    }
    assert!(!is_shell("tauri_like"));
    assert!(!is_shell("spectacle"));
    for krate in IO_CRATES {
        assert!(is_io(krate), "{krate} is not refused");
    }
    assert!(!is_io("tokio-like-but-not"));
}

#[test]
fn the_scan_sees_what_it_looks_for() {
    // An example manifest, written for the test: a dependency in each kind of table, and what
    // is not one.
    let manifest = r#"
[package]
name = "comptoir-example"
description = "tauri = not a dependency"
# tauri = "2"

[dependencies]
# tokio = "1"
chrono = { workspace = true } # tokio = { version = "1"
uuid.workspace = true
"quoted" = "1"
shell = { package = "tauri", version = "2" }
literal = { package = 'tauri-specta', version = "2" }
net = { version = "1", package = 'tokio' }
odd = { version = '=1 #{', features = ["package"], package = 'smol' }
spread = { version = "1", features = [
    "not-a-dependency",
] }

[dev-dependencies]
sqlx = "0.8"

[build-dependencies]
tauri-build = "2"

[target.'cfg(target_os = "macos")'.dependencies]
objc2 = "0.6"

[dependencies.reqwest]
version = "0.12"

[dependencies.alias]
package = "hyper"

[dependencies.literal-alias]
package = 'rmcp'

[features]
tokio = []

[lints.rust]
unsafe_code = "forbid"
"#;
    let found: Vec<String> = dependencies(manifest)
        .into_iter()
        .map(|d| d.krate)
        .collect();
    assert_eq!(
        found,
        [
            "chrono",
            "uuid",
            "quoted",
            "tauri",
            "tauri-specta",
            "tokio",
            "smol",
            "spread",
            "sqlx",
            "tauri-build",
            "objc2",
            "reqwest",
            "hyper",
            "rmcp",
        ]
    );
}

#[test]
fn a_member_that_lists_the_example_data_outside_its_dev_dependencies_fails_naming_the_entry() {
    // An example manifest, written for the test: a context that lists the example data for its
    // tests, as it may, and for its code, as it may not.
    let root =
        "[workspace.dependencies]\ncomptoir-example-data = { path = \"crates/example-data\" }\n";
    let manifest = "[package]\nname = \"comptoir-profitability\"\n\n[dependencies]\ncomptoir-example-data = { workspace = true }\n\n[dev-dependencies]\ncomptoir-example-data = { workspace = true }\n\n[target.'cfg(unix)'.dev-dependencies.comptoir-example-data]\nworkspace = true\n\n[build-dependencies.sample]\npackage = \"comptoir-example-data\"\n";
    assert_eq!(
        breaches(
            "profitability",
            "crates/profitability/Cargo.toml",
            manifest,
            root
        ),
        [
            "crates/profitability/Cargo.toml: `[dependencies] comptoir-example-data = { workspace = true }` lists `comptoir-example-data`, a test crate, which only the tests list, or the app crate behind a feature the release never turns on",
            "crates/profitability/Cargo.toml: `[build-dependencies.sample] package = \"comptoir-example-data\"` lists `comptoir-example-data`, a test crate, which only the tests list, or the app crate behind a feature the release never turns on",
        ]
    );
    assert!(test_crate_breaches("src-tauri/Cargo.toml", root, root, true).is_empty());
}

#[test]
fn the_app_crate_lists_the_example_data_only_behind_a_feature_the_release_never_turns_on() {
    // Example manifests of the app crate, written for the test: the example data optional behind
    // a feature of development, then turned on by the release in each way a feature can.
    let app = |features: &str, entry: &str| {
        format!(
            "[package]\nname = \"comptoir\"\n\n[features]\n{features}\n\n[dependencies]\n{entry}\n"
        )
    };
    let optional = "comptoir-example-data = { path = \"crates/example-data\", optional = true }";
    let development = "default = [\"desktop\"]\ndesktop = [\n    \"dep:tauri\",\n]\nsample = [\"dep:comptoir-example-data\"]";
    let breached =
        |manifest: &str| !test_crate_breaches("Cargo.toml", manifest, "", true).is_empty();

    assert!(!breached(&app(development, optional)));
    assert!(!breached(&app(
        "default = []\nsample = [\"comptoir-example-data\"]",
        "[dependencies.comptoir-example-data]\npath = \"crates/example-data\"\noptional = true"
    )));
    for (what, features, entry) in [
        (
            "listed without optional",
            development,
            "comptoir-example-data = { path = \"crates/example-data\" }",
        ),
        (
            "turned on by default",
            "default = [\"dep:comptoir-example-data\"]",
            optional,
        ),
        (
            "turned on by a feature the default turns on",
            "default = [\"desktop\"]\ndesktop = [\n    \"dep:tauri\",\n    \"sample\",\n]\nsample = [\"dep:comptoir-example-data\"]",
            optional,
        ),
        (
            "turned on by its implicit feature",
            "default = [\"comptoir-example-data\"]",
            optional,
        ),
        (
            "turned on by one of its features",
            "default = [\"comptoir-example-data/serde\"]",
            optional,
        ),
        (
            "turned on in a table of its own",
            "default = [\"comptoir-example-data\"]",
            "[dependencies.comptoir-example-data]\npath = \"crates/example-data\"\noptional = true",
        ),
    ] {
        assert!(breached(&app(features, entry)), "{what}");
    }
}

#[test]
fn the_example_data_is_held_to_the_rule_of_a_context_for_what_it_lists() {
    // An example manifest, written for the test: the example data listing a context and a store,
    // which it may not, while a context may list it among its dev-dependencies.
    let manifest = "[package]\nname = \"comptoir-example-data\"\n\n[dependencies]\ncomptoir-kernel = { workspace = true }\ncomptoir-recipes = { workspace = true }\ncomptoir-sqlite = { workspace = true }\n";
    assert_eq!(
        breaches(
            "example-data",
            "crates/example-data/Cargo.toml",
            manifest,
            ""
        ),
        [
            "crates/example-data/Cargo.toml: `[dependencies] comptoir-recipes = { workspace = true }` lists `comptoir-recipes`, another context, which only the app crate composes",
            "crates/example-data/Cargo.toml: `[dependencies] comptoir-sqlite = { workspace = true }` lists `comptoir-sqlite`, a store, which only the app crate composes",
        ]
    );
    let context = "[package]\nname = \"comptoir-recipes\"\n\n[dev-dependencies]\ncomptoir-example-data = { path = \"../example-data\" }\n";
    assert!(breaches("recipes", "crates/recipes/Cargo.toml", context, "").is_empty());
}

/// A binary a manifest declares, `[[bin]]`: its `path` and its `required-features`.
#[derive(Default)]
struct Binary {
    path: Option<String>,
    required_features: Vec<String>,
}

/// The binaries a manifest declares. A list of `required-features` may span several lines, up to
/// its closing `]`; one never closed fails the test that reads it.
fn binaries(manifest: &str) -> Vec<Binary> {
    let mut binaries: Vec<Binary> = Vec::new();
    let mut in_a_binary = false;
    // The text of a list of required features read so far, while its `]` is still to come.
    let mut open_list: Option<String> = None;
    for line in manifest.lines() {
        let code = without_comment(line).trim();
        if let Some(list) = open_list.as_mut() {
            list.push(' ');
            list.push_str(code);
            if code.contains(']') {
                let list = open_list.take().unwrap_or_default();
                if let Some(binary) = binaries.last_mut() {
                    binary.required_features = strings_in(&list);
                }
            }
            continue;
        }
        if code.starts_with('[') {
            in_a_binary = code == "[[bin]]";
            if in_a_binary {
                binaries.push(Binary::default());
            }
            continue;
        }
        let Some(binary) = binaries.last_mut().filter(|_| in_a_binary) else {
            continue;
        };
        match key_of(code).as_str() {
            "path" => binary.path = value_of(code, "path").and_then(string_value),
            "required-features" => {
                let list = value_of(code, "required-features").unwrap_or_default();
                if list.contains(']') {
                    binary.required_features = strings_in(list);
                } else {
                    open_list = Some(list.to_string());
                }
            }
            _ => {}
        }
    }
    assert!(
        open_list.is_none(),
        "a list of required-features of a [[bin]] is never closed by `]`"
    );
    binaries
}

/// The paths of the binaries a manifest declares, `path` of each `[[bin]]`.
fn binary_paths(manifest: &str) -> Vec<String> {
    binaries(manifest)
        .into_iter()
        .filter_map(|binary| binary.path)
        .collect()
}

/// What the app crate's manifest, shown as `shown`, breaks of the rule of the journeys' shell: the
/// release turns on the feature `journeys` or a dependency it turns on, or a binary under
/// `src/bin/` requires a feature the release leaves off, so that the bundler would ship a binary
/// the release does not build.
fn journeys_breaches(shown: &str, manifest: &str) -> Vec<String> {
    let mut found = Vec::new();
    if release_turns_on(manifest, FEATURE_OF_THE_JOURNEYS) {
        found.push(format!(
            "{shown}: the release turns on the feature `{FEATURE_OF_THE_JOURNEYS}`, the journeys' shell, which is never shipped"
        ));
    }
    let features = features(manifest);
    for turned_on in features.get(FEATURE_OF_THE_JOURNEYS).into_iter().flatten() {
        if let Some(key) = turned_on.strip_prefix("dep:")
            && release_turns_on(manifest, key)
        {
            found.push(format!(
                "{shown}: the release turns on `{key}`, which the journeys' shell alone needs"
            ));
        }
    }
    for binary in binaries(manifest) {
        let Some(path) = binary
            .path
            .filter(|path| path.starts_with(FOLDER_OF_BUNDLED_BINARIES))
        else {
            continue;
        };
        for feature in binary.required_features {
            if !release_turns_on(manifest, &feature) {
                found.push(format!(
                    "{shown}: the binary `{path}` is under `{FOLDER_OF_BUNDLED_BINARIES}`, whose every file Tauri's bundler adds to the application, and requires `{feature}`, which the release leaves off"
                ));
            }
        }
    }
    found
}

#[test]
fn the_journeys_shell_stays_out_of_the_release() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("the app crate");
    let mut found = journeys_breaches("src-tauri/Cargo.toml", &manifest);
    let declared = binary_paths(&manifest);
    let bundled = root.join(FOLDER_OF_BUNDLED_BINARIES);
    for entry in std::fs::read_dir(&bundled).into_iter().flatten() {
        let name = entry.expect("a file of src/bin/").file_name();
        let path = format!("{FOLDER_OF_BUNDLED_BINARIES}{}", name.to_string_lossy());
        if !declared.contains(&path) {
            found.push(format!(
                "src-tauri/{path} is no binary the manifest declares: Tauri's bundler adds every file of `{FOLDER_OF_BUNDLED_BINARIES}` to the application"
            ));
        }
    }
    assert!(
        binary_paths(&manifest).len() > 1,
        "the scan reads no binary of the journeys"
    );
    assert!(
        binaries(&manifest)
            .iter()
            .any(|binary| binary.required_features == [FEATURE_OF_THE_JOURNEYS]),
        "the scan reads no feature the binary of the journeys requires"
    );
    assert!(
        features(&manifest).contains_key(FEATURE_OF_THE_JOURNEYS),
        "the app crate declares no feature `{FEATURE_OF_THE_JOURNEYS}`"
    );
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn a_release_that_would_ship_the_journeys_shell_fails_naming_why() {
    // Example manifests of the app crate, written for the test.
    let app = |features: &str, binary: &str| {
        format!(
            "[package]\nname = \"comptoir\"\n\n[[bin]]\nname = \"an-example\"\npath = \"{binary}\"\nrequired-features = [\"journeys\"]\n\n[features]\n{features}\n\n[dependencies]\naxum = {{ version = \"=0.8.9\", optional = true }}\n"
        )
    };
    let apart = "default = [\"desktop\"]\ndesktop = [\"dep:tauri\"]\njourneys = [\"dep:axum\"]";
    assert!(journeys_breaches("Cargo.toml", &app(apart, "src/journeys/main.rs")).is_empty());

    assert_eq!(
        journeys_breaches(
            "Cargo.toml",
            &app(
                "default = [\"desktop\"]\ndesktop = [\"dep:tauri\", \"journeys\"]\njourneys = [\"dep:axum\"]",
                "src/journeys/main.rs"
            )
        ),
        [
            "Cargo.toml: the release turns on the feature `journeys`, the journeys' shell, which is never shipped",
            "Cargo.toml: the release turns on `axum`, which the journeys' shell alone needs",
        ]
    );
    assert_eq!(
        journeys_breaches(
            "Cargo.toml",
            &app(
                "default = [\"desktop\"]\ndesktop = [\"dep:tauri\", \"axum/http1\"]\njourneys = [\"dep:axum\"]",
                "src/journeys/main.rs"
            )
        ),
        ["Cargo.toml: the release turns on `axum`, which the journeys' shell alone needs"]
    );
    assert_eq!(
        journeys_breaches("Cargo.toml", &app(apart, "src/bin/journeys.rs")),
        [
            "Cargo.toml: the binary `src/bin/journeys.rs` is under `src/bin/`, whose every file Tauri's bundler adds to the application, and requires `journeys`, which the release leaves off"
        ]
    );
    // A list of required features written on several lines is read whole.
    let over_lines = "[package]\nname = \"comptoir\"\n\n[[bin]]\nname = \"an-example\"\npath = \"src/bin/journeys.rs\"\nrequired-features = [\n    \"desktop\", # the window\n    \"journeys\",\n]\n\n[features]\ndefault = [\"desktop\"]\ndesktop = []\njourneys = []\n";
    assert_eq!(
        journeys_breaches("Cargo.toml", over_lines),
        [
            "Cargo.toml: the binary `src/bin/journeys.rs` is under `src/bin/`, whose every file Tauri's bundler adds to the application, and requires `journeys`, which the release leaves off"
        ]
    );
    // A binary the release builds and ships may live under `src/bin/`: one that requires no
    // feature, or only the desktop's.
    for required in ["", "required-features = [\"desktop\"]\n"] {
        let shipped = format!(
            "[package]\nname = \"comptoir\"\n\n[[bin]]\nname = \"an-example-server\"\npath = \"src/bin/an_example_server.rs\"\n{required}\n[features]\n{apart}\n"
        );
        assert!(
            journeys_breaches("Cargo.toml", &shipped).is_empty(),
            "{required}"
        );
    }
}
