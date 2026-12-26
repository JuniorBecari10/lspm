# lspm

A standalone, cross-platform package manager for LSP and DAP servers,
linters, and formatters. It reads from the [Mason](https://github.com/mason-org/mason-registry)
registry without depending on Neovim or any specific editor.

Version: **0.3.0**.

## Motivation

A long time ago I primarily used Neovim for coding, and I used Mason for installing the tools I needed.
Now, I use [Helix](https://helix-editor.com/), and now I am unable to use Mason again for installing those tools.
From this pain, `lspm` was born, with the goal of providing a single and standardized way for installing
LSP and DAP servers, linters and formatters for _any editor_, by exposing a single binary for each
installed tool to be used by your editor.

> NOTE: Some tools can provide more than one binary.

## Why this name?

`lspm` is short for _LSP Manager_, or _LSP Management_, although it doesn't manage only LSP servers;
it also manages packages that are DAP servers, linters and formatters as well.

## Status

`lspm` is under active development, with core operations working reliably, with them having been tested across
several packages from the registry, across many different situations. Most of the packages are already supported;
see the table below for the current state of the implementation:

### Current state

#### Interfaces

- [x] CLI
- [ ] TUI
- [ ] GUI

#### CLI

- [x] Install packages
- [x] Remove packages
- [x] List packages
- [x] Search packages
- [x] Info about packages
- [x] Delete data
- [x] Registry version manipulation
- [x] Synchronize packages to registry

#### Install Targets

- [x] npm
- [x] Go
- [x] Cargo
- [x] NuGet
- [x] Gem
- [x] PyPI
- [x] LuaRocks
- [x] Composer
- [x] Opam
- [x] GitHub Assets
- [x] Download
- [ ] Build

## Usage

```sh
# install one or more packages
lspm install gopls rust-analyzer
lspm i gopls rust-analyzer   # short alias

# remove one or more packages
lspm remove gopls
lspm remove --all            # remove everything installed

# list packages
lspm list                    # everything in the registry
lspm list --installed        # only what's installed
lspm list --verbose          # multi-line detail per package

# search by name (regex)
lspm search '^rust'
lspm search debug --installed

# skip confirmation prompts
lspm install gopls --yes
```

For more information, run `lspm --help`.

## How it works

The source of truth for `lspm` is the Mason registry.
Everything it does is described there.

A quick summary of the steps:

1. The registry is fetched from the GitHub Releases, and cached locally as a JSON file;

1. The package definitions use a small DSL for templating, so `lspm` has an embedded parser for them.
   It lexes, parses and evaluates the expressions to generate a ready-to-use registry to be used to install your packages;

1. `lspm` scans all the entries of the packages you want to install and selects the most specific one that matches your system;

1. Then, it performs the installation of the package, either by orchestrating the use of different package managers, or by downloading
   a _zip_ file from GitHub Releases, extracting it and putting the binary for you to use.

After those steps, your requested packages will be ready to be used!

### Features

- All steps are done atomically. Installation is done in a temporary folder first, and then moved atomically to its final location.
   When removing packages it also performs the action atomically. This is done to prevent half states.

- Some packages need _shims_, which are small wrapper scripts that run the installed tool for you, in case it doesn't have an executable
   file ready to be used;

- `lspm` keeps a file lock to prevent two or more instances from running at the same time.

## Building from source

Requires at least *Rust 1.89*.

```sh
git clone https://github.com/JuniorBecari10/lspm
cd lspm
cargo build --release
```

## Supported platforms

Linux, macOS and Windows. It does platform-specific behavior for each one of them, so that the installed tool runs flawlessly.
All of them should be supported, though all the testing so far has been done on Linux.

## Contributing

Contributions are welcome. You can do so by doing Pull Requests and opening Issues.
If you notice any undesirable behavior, please don't hesitate and open an Issue about it.
By doing so, you will help making `lspm` better for everyone.

## License

See `LICENSE`.
