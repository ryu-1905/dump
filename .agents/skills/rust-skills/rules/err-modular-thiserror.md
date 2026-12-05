# err-modular-thiserror

> Structure `thiserror` errors modularly near their unit of fallibility using layered `Error` structs, `#[error(transparent)]` `Kind` enums, and `#[non_exhaustive]`

## Why It Matters

A single monolithic `crate::Error` / `error.rs` enum that flattens every failure into one giant list obscures context (which file, line, or operation failed) and couples unrelated modules. Locating small, layered error types next to the functions or modules that fail preserves rich causal chains while keeping `match` ergonomics and forward compatibility.

## Bad

```rust
// Monolithic, flattened crate-wide error enum
#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("parse int error: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
    #[error("no semicolon")]
    NoSemicolon,
}
// Caller loses *which* file or *which* line failed!
```

## Good

1. **Locate errors near their unit of fallibility** (module/operation-specific types rather than one global `errors.rs`).
2. **Layer context (`struct`) over cause (`Kind` enum)** so every layer adds its own context (`path`, `line`, etc.) and delegates `Display`/`source` cleanly.
3. **Mark error structs and variants `#[non_exhaustive]`** so adding fields or variants is non-breaking.
4. **Use `#[error(transparent)]` on `Kind` wrapper enums** and small scoped closures when multiple steps share the same outer context.

```rust
use std::{io, num::ParseIntError, path::Path};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("error reading `{path}`")]
#[non_exhaustive]
pub struct FromFileError {
    pub path: Box<Path>,
    pub source: FromFileErrorKind,
}

#[derive(Debug, Error)]
#[error(transparent)]
pub enum FromFileErrorKind {
    ReadFile(#[from] io::Error),
    Parse(#[from] ParseError),
}

#[derive(Debug, Error)]
#[error("invalid data on line {}", self.line + 1)]
#[non_exhaustive]
pub struct ParseError {
    pub line: usize,
    pub source: ParseErrorKind,
}

#[derive(Debug, Error)]
pub enum ParseErrorKind {
    #[error("no semicolon")]
    #[non_exhaustive]
    NoSemicolon,

    #[error("invalid integer")]
    #[non_exhaustive]
    ParseInt(#[from] ParseIntError),
}

// Scoped closure lets `?` convert inner errors into `FromFileErrorKind` once,
// then attaches the outer `path` context in a single `.map_err(...)`.
pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Data, FromFileError> {
    let path = path.as_ref();
    let load = || -> Result<Data, FromFileErrorKind> {
        let raw = std::fs::read_to_string(path)?;
        Ok(parse_data(&raw)?)
    };
    load().map_err(|source| FromFileError {
        path: path.into(),
        source,
    })
}
```

## When to Apply vs. Keep Simple

- **Use modular layered errors** in libraries, multi-module backends, or domain/config/parser layers where knowing *where* and *why* a failure happened matters.
- **At the HTTP boundary (e.g., Axum `IntoResponse`):** You can still map modular domain errors (`ConfigError`, `GradingError`, `NoteError`) into a top-level HTTP `AppError` (or implement `IntoResponse` per domain error) without flattening all internal details into one giant enum.

## Reference

- [Modular Errors with Rust's thiserror](https://gist.github.com/quad/a8a7cc87d1401004c6a8973947f20365)

## See Also

- [err-thiserror-lib](err-thiserror-lib.md) - Use `thiserror` for library error types
- [err-custom-type](err-custom-type.md) - Define custom error types for domain-specific failures
- [err-source-chain](err-source-chain.md) - Preserve error chains with `#[source]` or `source()` method
- [api-non-exhaustive](api-non-exhaustive.md) - Forward-compatible enums
