//! Placeholder:
//! ```ignore
//! Doc comment example
//! ```
#![allow(clippy::too_many_arguments)]
#![deny(clippy::cast_possible_truncation)]

pub mod debug_printer;
pub mod env;
pub mod expr;
pub mod inductive;
pub mod level;
pub mod name;
pub mod parser;
pub mod pretty_printer;
pub mod quot;
pub mod tc;
#[cfg(test)]
mod tests;
pub mod union_find;
pub mod unique_hasher;
pub mod util;

pub(crate) const STACK_SIZE: usize = 16_777_216;

/// **In-memory re-check entrypoint (added for the browser/WASM re-checker).**
///
/// Type-check a Lean export (lean4export format) supplied as in-memory bytes,
/// with no filesystem or stdin access — `config.export_file_path` is ignored.
/// Returns the number of declarations checked on success. A type error follows
/// nanoda's failure model and PANICS; a sandboxed caller (a WASM instance)
/// catches the resulting trap as "rejected". Use `num_threads <= 1` (the
/// default) so checking stays on one thread (WASM has no threads).
pub fn check_export_bytes(export_src: &[u8], config: util::Config) -> Result<usize, String> {
    let reader = std::io::BufReader::new(std::io::Cursor::new(export_src));
    let (export_file, _skipped_axioms) =
        parser::parse_export_file(reader, config).map_err(|e| e.to_string())?;
    let n = export_file.declars.len();
    export_file.check_all_declars();
    Ok(n)
}
