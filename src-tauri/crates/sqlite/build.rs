//! `sqlx::migrate!` embeds the migrations at build, but the compiler watches only the files it
//! included: a new migration, or a new fixture migration of the tests, rebuilds the crate only
//! through these lines (see the documentation of `migrate!`, "Triggering Recompilation").

fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-changed=tests/fixtures/migrations");
}
