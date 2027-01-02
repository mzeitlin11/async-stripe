# OpenAPI code generation

This crate generates async-stripe from Stripe's [OpenAPI specification](https://github.com/stripe/openapi). Run
commands from this directory. Generated code is formatted with nightly rustfmt, which has to be installed.

## Commands

```sh
# Generate and format code in `out`, then copy it into the repository
cargo run --release -- generate
# Only write the result to `out`
cargo run --release -- generate --no-install
# Move to the latest Stripe release, or to an exact one such as `v2343`
cargo run --release -- generate --update-spec latest
# Write the component and crate graphs to `out/graphs`
cargo run --release -- graph
```

`--help` lists the other commands and options. The Stripe release in use is pinned in `version.json`, and its spec is
downloaded to `spec3.sdk.json` when that is missing, malformed or from another release.

### Checking a change

CI fails if generating leaves any change in the repository. To see what a change to the generator does to the
generated code, start from a clean `generated` tree and run:

```sh
cargo run --release -- generate
git -C .. status --short -- ':(exclude)openapi'
```

## Pipeline

The generator lowers the spec through 2 representations:

- `StripeApi` (`src/stripe_api.rs`) is what Stripe declares, without saying how it looks in Rust.
- `RustApi` (`src/rust_api.rs`) is the above converted to a representation as Rust code.

In both, every declaration is an item with an `ItemId`, and types refer to each other only by ID. Every stage after Lower
works on the `RustApi`. The exceptions are `Origins`, which tell Merge and Name where items were found in the spec, and
the packages that Place starts from.

| Stage | Code | Decides |
|---|---|---|
| Parse | `parse/` | What the spec declares, including details it leaves to be guessed, like currencies and ID types. Drops components that no request or event leads to. |
| Lower | `lower/` | The Rust declaration of every item that is used, including the names of fields, variants and requests, and how the options of a union are told apart. Decides which components only refer to others by ID, and applies overrides. |
| Merge | `merge.rs` | Which types within a component are the same and become one, and what that one is called (matching legacy behavior for now, subject to simplification in the future). |
| Analyze | `analyze.rs` | Which items are sent or received, and which can be `Copy` or `Eq`. |
| Name | `names.rs` | The names of all other types, after where they were found in the spec. |
| Place | `place/` | The crate of every component, the file and visibility of every item, the features that need each file, the resulting crate dependencies, and what the crates that users depend on export. |
| Print | `print/` | Only how things are written, including how modules declare and export each other. |

`Definitions::new` in `src/definitions.rs` runs every stage before Place, and `CodeGen::new` in `src/codegen.rs` runs
Place.

### Where changes belong

- **How something looks in Rust**: `lower/`. Traits, crate dependencies and printing follow from the
  `RustType` chosen there.
- **Merging more types**: `merge.rs`. `Shape` is what has to match, and `merged_name` decides whether matching items
  mean the same thing.
- **Different crates or files**: `gen_crates.toml`, or `place/` for different rules. Moving a type does not rename it.
- **What comes with the feature of a resource**: `place/resource_features.rs`.
- **Objects that others only refer to by ID, unlike in the spec**: `REFERRED_TO` and `REFERENCE_ONLY` in
  `lower/mod.rs`.

### Legacy behavior

Two pieces exist only so that the output does not change, and are marked as legacy in the code. Both can be deleted
without affecting other code, but this changes the public API:

- `LegacyLabels` in `merge.rs` stops identical types from being merged when the names or docs of their nested types
  differ. Without it, about 20% of all types are merged with another.
- `type_traits` in `analyze.rs` treats a `HashMap` as never being `Eq`, so types containing one do not derive it.

## Crate organization

`async-stripe` is what users depend on, with a feature for each resource. `async-stripe-webhook` is the same for those
who only receive events. Both export types from the other crates, so moving a type between those does not affect their users.

`gen_crates.toml` lists the crates and which packages or components of the spec belong to them. The order matters: a
crate can only use types from those before it. Everything the file leaves out goes in the crate that uses it, or in
`async-stripe-shared` if several do or an earlier one does. The crates that a shared type belongs to reexport it,
for those who depend on them directly and would not know where it is written: the one with its requests, or for other
types, each that uses it. `crate_info.md` in the repository root shows the result,
and `generate --emit-warnings` lists the components that nothing uses.

### Features

A resource comes with everything that its requests use and everything those types contain, but not with what
expandable fields can expand to, since that would be most of the API. Whatever no resource needs, like errors, is
always compiled.

Generated crates also have a hidden `__<resource>_types` feature for the types without the requests, which the same
resource enables in the crates that depend on them. Generation fails if something can be compiled without a type that it
uses.

### Handwritten manifests

Generating replaces the features between the markers in the manifests of `async-stripe` and `async-stripe-webhook`.
A new crate has to be added by hand to the dependencies of both, and to their `serialize`, `deserialize` and
`redact-generated-debug` features. A test checks those features.
