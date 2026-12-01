# DMR Key Generation Console

A hardened desktop console for generating DMR encryption keys (AES-256, AES-128, and legacy ARC4 40-bit).
Keys come from the operating system CSPRNG, live only in locked, guarded and encrypted memory, are never
written to disk, and are destroyed automatically.

Runs on Windows 10 / 11 and Linux (X11 and Wayland).

## Features

**Key generation**
- AES-256 (64 hex), AES-128 (32 hex) and ARC4-40 (10 hex, flagged as legacy)
- 1 to 100 keys per batch, numbered with DMR key IDs (1 to 255)
- A 24-bit key check value (KCV) for every AES key, so the key loaded into each radio can be checked
  without showing it
- Keys shown in groups of four, upper or lower case, copied as one continuous hex string

**Exposure control**
- Keys stay masked. Hold the pointer on a key to see it, or switch to toggle mode
- Windows Hello verification (face, fingerprint or PIN) before any key is revealed or copied. This is on by
  default when Hello is set up, and `--require-operator` makes it mandatory
- Every key is hidden when the console loses focus or is minimised
- The window is excluded from screenshots, screen recording and screen sharing (Windows)
- Copied keys are kept out of clipboard history, cloud clipboard and clipboard monitors. The clipboard
  is cleared after 10 to 60 seconds, but only if it still holds the key
- Keys are destroyed automatically after 1 to 15 minutes
- Emergency wipe (Ctrl+Shift+X) destroys every key, clears the clipboard and revokes the operator session

**Assurance**
- Power-on self-tests in the style of FIPS 140-3:
  - AES known-answer tests (FIPS 197)
  - KCV and hex encoder known-answer tests
  - RNG repetition and stuck-value tests
  - A secure-memory round trip

  If any test fails, generation is disabled.
- A continuous RNG health test runs on every batch
- A session journal in UTC records every security event. It never contains key material
- A system integrity page reports each protection the console applied to itself
- Classification banner above and below the console and in the window title. The presets are UNCLASSIFIED,
  CUI, CONFIDENTIAL, SECRET and TOP SECRET, or set your own text and colour

**Platform integration**
- Windows 11:
  - title bar coloured to match the console
  - window border in the classification colour
  - rounded corners
- Windows 10: dark title bar
- Follows the system light or dark theme. The graphite scheme is dark and the paper scheme is light
- Night scheme for dark rooms: black with every element in shades of red, like a red torch, so operators
  keep their night vision (`--theme night`)
- Spring animations throughout: buttons, toggles, segmented controls, the sidebar highlight, page changes,
  keys sliding in, a left-to-right reveal and a dissolve on destruction. They switch off when Windows'
  "Show animations" setting is off

## Usage

```
dmr_hex [--marking TEXT] [--marking-color RRGGBB] [--theme dark|light|night|system] [--require-operator] [--self-test]
```

| Option | Effect |
| --- | --- |
| `--marking SECRET` | Classification banner. Uses a preset name or any text, and locks the marking for the session |
| `--marking-color 0033A0` | Banner colour for a custom marking |
| `--theme night` | Force the colour scheme: `dark`, `light` or `night` (red light) |
| `--require-operator` | Windows Hello is mandatory and cannot be turned off in the console |
| `--self-test` | Run the self-tests and apply the process protections, print a report, exit 0 on pass |

Example for a Dutch ministry workstation:

```
dmr_hex --marking "STG. CONFIDENTIEEL" --marking-color 0033A0 --require-operator
```

| Shortcut | Action |
| --- | --- |
| Ctrl+G | Generate |
| Esc | Hide all keys |
| Ctrl+L | Lock the operator session |
| Ctrl+Shift+X | Emergency wipe |

Run `dmr_hex --self-test` once on every workstation before you use it operationally. Every line should read
`PASS` or `ACTIVE`.

## Security

See [docs/SECURITY.md](docs/SECURITY.md) for the threat model, how each protection works, and the risks
that remain.

## Build

Requires Rust 1.85 or newer.

```sh
cargo build --release
./target/release/dmr_hex --self-test
```

- **Windows:** use the MSVC toolchain. `.cargo/config.toml` links the C runtime statically and enables Control
  Flow Guard, CET shadow stacks, high-entropy ASLR and DEP.
- **Linux:** you need the usual X11 / Wayland / OpenGL development packages:
  ```sh
  apt install libxkbcommon-dev libgl1-mesa-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libwayland-dev
  ```

  The Linux build gets full RELRO and a non-executable stack.

CI builds and tests both platforms on every push, runs the self-test on the release binary and publishes it
with a SHA-256 checksum.

The `dev-screenshot` feature exists only so that development builds can photograph their own window. It
turns off the capture shield. Never use it for operational builds.

## Layout

```
src/
├── main.rs        process hardening, options, self-test mode
├── keymem.rs      locked, guarded, sealed memory for the keys on screen
├── crypto.rs      generation, KCV, health and known-answer tests
├── clipboard.rs   isolated clipboard with verified clearing
├── journal.rs     in-memory session journal
├── config.rs      algorithms, policy, markings, options
├── platform/      Windows and Linux hardening, window integration, Windows Hello
├── app/           console state, pages and chrome
└── ui/            theme, vector icons, widgets
```

## Licences

The interface fonts are IBM Plex Sans and IBM Plex Mono, under the SIL Open Font License
([assets/fonts/OFL.txt](assets/fonts/OFL.txt)).

[docs/README.md](docs/README.md) is a practical guide to configuring DMR radios.
