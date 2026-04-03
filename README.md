# CronyxCli
A CLI tool for the Cronyx programming language.

---

## Distribution

The Cronyx toolchain is distributed in two parts:

- **`cronyx` (this repo)** — the CLI tool. Installed via Homebrew (macOS/Linux) or Scoop (Windows).
- **`cronyxc`** — the compiler. Installed and managed by the CLI via `cronyx toolchain install`.

Homebrew and Scoop no longer distribute the compiler directly. After installing `cronyx`, run:

```
cronyx toolchain install <version>
```

to download and install a compiler version. The CLI resolves the correct compiler automatically when you run `cronyx run` or `cronyx build`.

### CLI Release Assets

Each `cronyx` release on GitHub publishes the following assets:

```
cronyx-<version>-macos-arm64.tar.gz
cronyx-<version>-macos-x86_64.tar.gz
cronyx-<version>-linux-x86_64.tar.gz
cronyx-<version>-linux-arm64.tar.gz
cronyx-<version>-windows-x86_64.zip
checksums.txt
```

`checksums.txt` uses standard `sha256sum` format: `<hash>  <filename>` per line.

---

## Project Manifest: `cronyx.toml`

Every Cronyx project has a `cronyx.toml` at its root.

```toml
[package]
name = "my-app"
version = "0.1.0"
entry = "main.cx"          # optional; defaults to main.cx

[compiler]
version = "0.1.3"          # which cronyxc version to use

# [dependencies]            # reserved for future package management
# utils = { path = "../utils" }
```

**Design decisions:**

- `entry` field explicitly names the entry file rather than relying on a convention that is invisible to newcomers
- `[compiler]` as its own section leaves `[package]` clean and makes the version constraint easy to find/edit
- `[dependencies]` is reserved now so the schema doesn't need a breaking change when packages land

---

## Commands

### `cronyx run [-- <args>]`

1. Walk up from CWD to find `cronyx.toml`
2. Parse manifest, resolve entry file
3. Locate `cronyxc` (see Compiler Resolution below)
4. Invoke `cronyxc <entry> --outdir <build_dir>` then run the output (or for the interpreter model: invoke `cronyxc <entry>` directly since it runs inline)
5. Forward any `<args>` after `--` to the program

**Consideration:** the current compiler interprets rather than emitting a binary. For now `cronyx run` just invokes `cronyxc` which runs the program. When compilation to LLVM lands, `run` will compile to a temp dir then exec the binary.

### `cronyx build [--outdir <dir>]`

Same as `run` minus the execution step. Writes debug dumps to `<outdir>` (default: `./build`). Useful for CI and inspecting output.

### `cronyx new <name>`

Scaffolds a new project:

```
my-app/
  cronyx.toml
  main.cx
```

`main.cx` contains a minimal hello-world. `cronyx.toml` is pre-filled with the version of `cronyx` that scaffolded it.

Alternatively you can initialize within a directory using `cronyx init`.

### `cronyx test [--filter <pattern>]`

See the Test System section below.

### `cronyx version`

Prints the CLI tool version. Distinct from the compiler version (`cronyxc --version`).

### `cronyx toolchain`

Subcommands for managing installed compiler versions. See Compiler Version Management.

---

## Compiler Version Management

### Phase 1 — Warn on Mismatch (ship with this)

`cronyx` looks for `cronyxc` in the toolchain directory first, then falls back to `cronyxc` on `PATH`. If `[compiler] version` is set in `cronyx.toml` and the found binary reports a different version, print a warning and continue:

```
warning: cronyx.toml requires cronyxc 0.1.3, but found 0.1.4
```

### Phase 2 — Toolchain Directory

Install compilers to `~/.cronyx/toolchains/<version>/cronyxc`. Resolution order:

1. If `[compiler] version` is set: look in `~/.cronyx/toolchains/<version>/cronyxc`
2. Fall back to `cronyxc` on PATH
3. If nothing found: error with install instructions

### `cronyx toolchain install <version>`

Downloads and installs the specified compiler version.

**Download source:** `https://github.com/brendancron/CronyxLang/releases`

**Asset naming convention:**

```
cronyxc-<version>-macos-arm64.tar.gz
cronyxc-<version>-macos-x86_64.tar.gz
cronyxc-<version>-linux-x86_64.tar.gz
cronyxc-<version>-linux-arm64.tar.gz
cronyxc-<version>-windows-x86_64.zip
checksums.txt
```

**Install flow:**
1. Determine OS and architecture at runtime
2. Fetch `checksums.txt` for the release
3. Download the platform-specific archive with progress output
4. Verify SHA256 against `checksums.txt`
5. Extract `cronyxc` (or `cronyxc.exe` on Windows) to `~/.cronyx/toolchains/<version>/`
6. Set executable permissions (Unix)

**Checksum format:** standard `sha256sum` output — `<hash>  <filename>` per line.

### `cronyx toolchain list`

Lists all installed compiler versions found under `~/.cronyx/toolchains/`.

### `cronyx toolchain uninstall <version>`

Removes `~/.cronyx/toolchains/<version>/` entirely.

### Auto-install (opt-in)

Off by default. Enable via `CRONYX_AUTO_INSTALL=1` or a future `~/.cronyx/config.toml` flag. When enabled, a version mismatch triggers an automatic `toolchain install` instead of a warning. Off by default so CI machines don't make surprise network calls.

**Platform matrix:**

| OS      | Arch    | Archive     | Binary        |
|---------|---------|-------------|---------------|
| macOS   | arm64   | `.tar.gz`   | `cronyxc`     |
| macOS   | x86_64  | `.tar.gz`   | `cronyxc`     |
| Linux   | x86_64  | `.tar.gz`   | `cronyxc`     |
| Linux   | arm64   | `.tar.gz`   | `cronyxc`     |
| Windows | x86_64  | `.zip`      | `cronyxc.exe` |

---

## Test System (Future)

Not in scope for now. Tracked here for design continuity so the eventual implementation doesn't conflict with decisions made now.

### Planned layout

```
my-app/
  cronyx.toml
  main.cx
  tests/
    add.cx          + add.expected
    strings.cx      + strings.expected
```

`cronyx test` will find all `*.cx` files under `tests/`, run each via `cronyxc`, diff stdout against the paired `*.expected` file, and print a pass/fail summary.

### Design questions to settle before implementing

- **Annotation-based tests:** a `#[test]` marker inside `.cx` files (like Rust) is more ergonomic than separate files. The `#` character is not currently in the lexer. Decide on the annotation syntax before building the runner so both modes (file-based and annotation-based) can coexist cleanly.
- **Expected file extension:** the internal Rust harness uses `.txt`; user-facing tests should use `.expected`. Migrate the internal harness at the same time so there is one convention.

---

## `cronyx.toml` Discovery

Walk up the directory tree from CWD until `cronyx.toml` is found or the filesystem root is reached. Error with a helpful message if none is found:

```
error: no cronyx.toml found in current directory or any parent
hint: run `cronyx new <name>` to create a new project, or `cronyx run <file.cx>` to run a file directly
```

**Consideration — file mode fallback:** `cronyx run <file.cx>` (with an explicit path argument) bypasses manifest discovery and invokes `cronyxc` directly. This preserves backward compatibility with the current workflow where you do `cronyx ../tests/core/foo/main.cx`. With no `cronyx.toml` and no explicit file, error; with an explicit `.cx` path, run it directly.

---

## Build Output

Default output directory: `./build`. Controllable via `--outdir` and (future) a `[build] outdir` field in `cronyx.toml`.

---

## Implementation Order

| Step | What | Notes |
|------|------|-------|
| 1 | Set up `cronyx` binary target in `Cargo.toml` | `[[bin]] name = "cronyx"` |
| 2 | `cronyx toolchain` | `install`, `list`, `uninstall`; downloads from `github.com/brendancron/CronyxLang/releases` |
| 3 | `cronyx.toml` parsing | `toml` crate, `CronyxToml` struct, `[package]` + `[compiler]` sections |
| 4 | `cronyx run` and `cronyx build` | Manifest discovery walk; Phase 1 version warning; file-path fallback |
| 5 | `cronyx new` | Scaffold with template `cronyx.toml` and `main.cx` |
| 6 | Update Homebrew formula + Scoop manifest | Point to CronyxCli releases; remove compiler from formula |
| 7 | `cronyx test` | Future — see Test System section above |

---

## Open Questions

| Question | Options | Decision |
|----------|---------|----------|
| Should `cronyxc` be a versioned binary name on disk (e.g. `cronyxc-0.1.3`)? | Versioned vs plain | Plain `cronyxc` inside a versioned toolchain directory — `~/.cronyx/toolchains/<version>/cronyxc` |
| Where does `cronyx.toml` live for single-file scripts? | Always required vs optional | Optional — explicit `.cx` path bypasses it |
| Should `build` produce a standalone artifact or just a debug dump for now? | Interpreter has no artifact | For now `build` is "compile without running" — useful for type-checking in CI |
| Config file for user-level defaults (`~/.cronyx/config.toml`)? | Yes / No / Later | Later — not needed for Phase 1 |
| Should `cronyx toolchain` offer a `link` subcommand to put a version on PATH? | Yes / No / Later | Later — running via `cronyx run` is the intended model for now |
