# propkit

`propkit` is an experimental Rust property-based testing toolkit. The workspace combines:

- a library of reusable `proptest` strategies and helper types; and
- a `propkit` CLI that scans Rust source, recommends likely properties, generates standalone test
  files, and scaffolds VM-oriented test helpers.

The workspace is version `0.0.1` and uses Rust 2024. Its APIs and generated output should be treated
as early-stage: inspect generated tests before adopting them and pin the source revision when using
the library from another project.

## Implementation status

The reusable library currently exposes four modules with the `strategies` Cargo feature: `floats`,
`permutations`, `recursive`, and `slices`. The Cargo features `complex`, `chrono`, `regex`, and
`uuid` expose the modules `complex`, `datetimes`, `regex_props`, and `uuids`, respectively.

The repository also has integration property suites for collections, strings, numerics, sampling,
and composition. Those are test coverage in this repository, not currently public strategy modules.

The CLI implements `scan`, `generate`, and two `scaffold` variants. `generate --append` and
`generate --exclude` are accepted by Clap but are not applied by the current command handler. The
confidence filter and output path are implemented.

## Workspace layout

| Path                                      | Role                                                  |
| ----------------------------------------- | ----------------------------------------------------- |
| `propkit/src/strategies`                  | Feature-gated reusable strategies and helper types.   |
| `propkit/tests`                           | Domain property suites and public API checks.         |
| `propkit-cli/src/analyzer.rs`             | `syn` visitor and property recommendation heuristics. |
| `propkit-cli/src/generators/property.rs`  | Standalone `proptest` file generation.                |
| `propkit-cli/src/generators/smolvm.rs`    | smolvm helper module generator.                       |
| `propkit-cli/src/generators/testlinux.rs` | cross-compile, initramfs, and QEMU helper generator.  |
| `propkit-cli/tests`                       | CLI integration and property tests.                   |

The scanner walks every `.rs` file under the supplied path. It uses derives, trait implementations,
public function signatures, and function names to suggest properties such as hash/equality
consistency, ordering laws, serde round trips, codec round trips, and sort preservation.

## Build and install

```console
cargo build --workspace
cargo install --path propkit-cli
```

For a source checkout dependency on the library:

```toml
[dev-dependencies]
propkit = { path = "../propkit/propkit", features = ["strategies"] }
proptest = "1"
```

No default library features are enabled, so `propkit::strategies` is absent unless at least the
`strategies` feature (or a feature that includes it) is selected.

## Library features

| Feature      | Adds                                                                   |
| ------------ | ---------------------------------------------------------------------- |
| `strategies` | Float helpers, permutations, recursive trees, and Python-style slices. |
| `chrono`     | Date, time, datetime, and duration strategies; includes `strategies`.  |
| `complex`    | Finite and bounded `Complex64` strategies; includes `strategies`.      |
| `regex`      | Cached regex helpers for digits, words, hex, email, and IPv4 text.     |
| `uuid`       | Random-byte and RFC 4122 v4 UUID strategies plus a UUID regex.         |

Enable all currently exposed modules with:

```toml
propkit = {
  path = "../propkit/propkit",
  features = ["strategies", "chrono", "complex", "regex", "uuid"]
}
```

## Library usage

This example is derived from the public API integration tests:

```rust
use proptest::prelude::*;
use propkit::strategies::{permutations::arb_permutation, slices::arb_slice};

proptest! {
    #[test]
    fn permutation_keeps_every_index(perm in arb_permutation(8)) {
        let mut sorted = perm;
        sorted.sort_unstable();
        prop_assert_eq!(sorted, (0..8).collect::<Vec<_>>());
    }

    #[test]
    fn generated_slice_applies_without_panicking(slice in arb_slice(8)) {
        let values = (0..8).collect::<Vec<_>>();
        let _selected = slice.apply(&values);
    }
}
```

Other public entry points include `next_up_f64`, `next_down_f64`, `arb_tree`, `arb_leaf_only`,
`arb_complex`, the `arb_naive_*` date/time strategies, regex helpers, and UUID strategies.

## CLI usage

Analyze a crate or source tree:

```console
propkit scan ./my-crate
```

Preview a generated standalone property test file:

```console
propkit generate ./my-crate --dry-run --confidence high
```

Write the default `tests/propkit_properties.rs`, or select another output path:

```console
propkit generate ./my-crate
propkit generate ./my-crate -o tests/generated_properties.rs
```

Generated tests depend on `proptest`, but not on the `propkit` library. The command prints a
reminder to add `proptest` to the target crate's development dependencies.

Preview the infrastructure scaffolds before writing files:

```console
propkit scaffold smolvm --dry-run --crate-name my_crate
propkit scaffold testlinux --dry-run --crate-name my_crate
```

Without `--dry-run`, the default output paths are `tests/smolvm_helpers.rs` and
`tests/testlinux.rs`. The smolvm scaffold includes an RAII machine guard, port/TCP helpers, and
PostgreSQL/Redis fixtures. The TestLinux scaffold includes compiler, initramfs builder, and VM
runner abstractions with a QEMU HVF adapter. Their generated code depends on the corresponding host
tools and should be adapted to the consuming project's platform and test environment.

The `completions` command is handled before Clap parsing and is therefore absent from
`propkit --help`. Generate Nushell completions with:

```console
propkit completions > propkit-completions.nu
```

## Design documentation

- [Library and CLI design](docs/superpowers/specs/2026-04-29-propkit-lib-and-cli-design.md)
- [Implementation plans](docs/plans/)
- [Scaffold generator design and plan](docs/plans/2026-05-12-scaffold-generators.md)

## Development and testing

```console
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Useful narrower commands are:

```console
cargo test -p propkit --features strategies --test public_api
cargo test -p propkit --all-features
cargo test -p propkit-cli
cargo nextest run -p propkit-cli -- scaffold
```

Tests use `proptest!`, isolated temporary directories for file-writing cases, and subprocess tests
for CLI behavior. smolvm, TestLinux, and QEMU are not needed for the scaffold dry-run tests because
those tests validate generated source text rather than running the generated infrastructure.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
