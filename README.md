# OpenMSLA Plugin Template

A starting repository for plugins for [msla-core](https://github.com/OpenMSLA/msla-core). It builds a loadable shared library that speaks the core's plugin ABI and implements the main feature.

Copy it, rename the package in `Cargo.toml`, and replace the placeholder manifest and struct with your own code.

## What is inside

`src/manifest.rs` holds `MANIFEST`, a constant the macro reads at build time. The template ships with version `0` and plugin id `net.openmsla.template_plugin`.

`src/lib.rs` defines `TemplatePlugin` inside `#[plugin_macro::plugin] mod plugin`. The struct needs a `new()` constructor because the macro calls it to create the plugin instance. `PluginLifecycle` is implemented with `#[plugin_feat(main)]`, and its methods print on load and unload. `get_info` reports the version and id from the manifest.

The crate is compiled as a `cdylib`, so the output is a `.so` on Linux. Dependencies on `msla-plugin-system` and `plugin-macro` point at the `msla-core` git repository.

## Adding a feature

Each feature of the core is a trait with a matching `#[plugin_feat(<name>)]` attribute, for example `PluginLCDAdapter` with `#[plugin_feat(lcd_adapter)]`. Implement the trait on your struct in a separate impl block inside the same macro module.

Keep in mind that `main` is implemented by every plugin, while adapter features like `lcd_adapter` are not. The core's sanity check requires at least one plugin with the LCD adapter and rejects two or more, so the unmodified template cannot start the core on its own.

## Build

For a printer build use `cargo-zigbuild`:

```sh
cargo zigbuild --release --target aarch64-unknown-linux-gnu
```

The release workflow runs on `v*` tags and publishes artifacts for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu.2.17` for systems with older glibc. A host build with `cargo build --release` works for checking that the code compiles.

## Install

Put the `.so` from the release into the plugins directory set in `config.toml`:

```toml
[plugins]
path = "plugins"
```

Any file name with the `.so` extension is accepted; the core identifies the plugin by `plugin_id` from the manifest.

## Local work on the core

The `[patch]` block at the bottom of `Cargo.toml` is commented out. Uncomment it and point `msla-plugin-system` and `msla-plugin-macro` at a local `msla-core` checkout to build the plugin against unreleased changes.

---
**Created by AndcoolSystems under OpenMSLA project, 25 December, 2026**