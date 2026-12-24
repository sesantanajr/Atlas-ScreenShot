# Contributing

Thank you for helping. Reports, translations and code are welcome, in Portuguese, English or Spanish.

## Prepare the computer

Windows 10 or 11, 64-bit, with:

- [Rust](https://rustup.rs). The version is in [`rust-toolchain.toml`](rust-toolchain.toml) and installs itself.
- The C++ build tools of Visual Studio, which `rustup` offers to install. Without them, the `x86_64-pc-windows-gnullvm` target with [llvm-mingw](https://github.com/mstorsjo/llvm-mingw) also works.
- Only for the installer: the .NET SDK 8 or later, and WiX 5:

  ```powershell
  dotnet tool install --global wix --version 5.0.2
  ```

## Everyday commands

| To | Run |
| --- | --- |
| Open the program | `cargo run --package atlas-screenshot` |
| Run the tests | `cargo test --workspace` |
| Check style and common mistakes | `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` |
| Draw the pictures of the documentation again | `cargo test --workspace --test documentation -- --ignored` |
| Check the links of the documentation | `node tools/check_docs.mjs` |
| Write the policy templates and their reference | `node tools/policies/generate.mjs` |
| Make every file of a release, in `dist` | `pwsh packaging/build.ps1` |
| Check the installer without installing it | `pwsh packaging/msi/check.ps1 -Msi dist/Atlas-ScreenShot-2.0.1-x64.msi -Version 2.0.1` |
| Draw the pages of the installer | `pwsh packaging/msi/preview.ps1 -Msi dist/Atlas-ScreenShot-2.0.1-x64.msi -Out pages` |
| Check that the 1.x versions accept the files | `pwsh tests/legacy/run.ps1 -Release dist` |

What cargo starts never touches your own Atlas: `.cargo/config.toml` sets two variables that make it ignore the installed copy, use another data folder and leave the shortcuts and the settings of Windows alone. If you open the program in another way, set them first:

```powershell
$env:ATLAS_SANDBOX = "1"; $env:ATLAS_SCREENSHOT_DATA = "$env:TEMP\atlas-dev"
```

`tests/install` installs, upgrades and removes the program for real. It only runs in the throwaway machines of the workflow.

## Where things are

[docs/ARQUITETURA.md](docs/ARQUITETURA.md) (in Portuguese) has the map. In short: `crates/core` has the rules, `crates/ui` the interface toolkit and `crates/app` the program.

## Rules that keep installed copies working

- Never rename what the 1.x versions depend on: the list is in [docs/MIGRACAO-1X-PARA-2X.md](docs/MIGRACAO-1X-PARA-2X.md#o-contrato).
- `settings.json` belongs to 1.x and 2.x. Add options with a default; do not rename or remove any. What the program remembers by itself goes to `state.json`.
- A policy never changes its name, its values or its meaning. All of them are in [tools/policies/policies.mjs](tools/policies/policies.mjs), with their texts in the three languages. Change that file and run the generator: it writes the ADMX, the three ADML files and the reference pages. The tests compare them with the code and with the templates that were published before.
- Every text goes in `crates/app/src/strings.rs` in the three languages. The compiler does not accept a missing one. The ones of the installer are in `packaging/msi/Texts.wxi`, and `check.ps1` finds what is missing or does not fit.
- Nothing goes online except the search for updates, and nothing personal goes to the log.

## Send your change

1. Open an issue first if it is large, so that we agree on the way.
2. Keep each pull request about one thing, with a test when there is behavior to check.
3. Tell what changes for the person who uses the program, with a picture if it is visible.
4. A new dependency needs a reason, a compatible license and `cargo xtask notices`.
