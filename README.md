# osiqb

Single crate implementing the **OSI** standard for **semantic models** and converting **semantic layer queries** into raw SQL strings for different **dialects** (DuckDB, Databricks, and more as you add them).

## Layout

```
.
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── semantic.rs       # SemanticModel, SemanticModelQuery
│   └── dialect/
│       ├── mod.rs        # Dialect trait
│       ├── duckdb.rs
│       └── databricks.rs
└── README.md
```

Each [`Dialect`](src/dialect/mod.rs) implementation reads a [`SemanticModelQuery`](src/semantic.rs) and returns a `String` of SQL in that engine’s dialect.

## Requirements

Rust 1.74+ (see `rust-version` in `Cargo.toml`).

## Build

```bash
cargo build
cargo test
```

## License

Set `license` in `Cargo.toml` and add `LICENSE` / SPDX files as needed for your organization.
