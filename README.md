<p align="center">
  <img src="docs/emblem.svg" width="96" height="96" alt="">
</p>

<h1 align="center">DMR Key Generation Console</h1>

<p align="center">
  Encryption keys for DMR and other digital radios, generated on a hardened desktop console.<br>
  Windows 10 and 11, Linux (X11 and Wayland).
</p>

![Key generation in the graphite scheme](docs/screenshots/console-graphite.png)

The console generates AES-256, AES-128 and ARC4 40-bit keys, which you copy into the radio's programming
software. The keys come straight from the operating system's random number generator and are kept only in
memory while you work with them. Nothing is saved, and every key is wiped when you destroy it, when its
timer runs out, or when you close the console.

## Download

Get the latest build from the [releases page](https://github.com/RoshanZoro/DMR-Hex-Generator/releases).
Each binary has a `.sha256` file next to it. Compare the checksum before first use, then run
`dmr_hex --self-test` on the workstation. Every line of the report should say `PASS` or `ACTIVE`.

There is nothing to install. The Windows build is a single `.exe` with the C runtime linked in.

## Generating keys

Pick the algorithm, the number of keys (1 to 100) and the DMR key ID to start from (1 to 255), then press
Generate or Ctrl+G. AES-256 keys are 64 hex characters, AES-128 keys 32, and ARC4 keys 10. The console
warns you while ARC4 is selected, because a 40-bit key offers little protection. Use it only for radios
that cannot do AES.

Every AES key gets a key check value: the first six hex digits of the key encrypting a block of zeros.
Two people can compare those six characters to confirm they hold the same key, and a key list can record
which key belongs to which radio without containing the key.

Keys appear in groups of four and stay masked. Press and hold a key to read it, or switch to toggle mode
in the policy page. The copy button puts the key on the clipboard as one continuous string, in upper or
lower case.

## Keeping keys out of sight

- With Windows Hello set up, the console asks for your face, fingerprint or PIN before it reveals or copies
  a key. One check lasts between 30 seconds and 15 minutes. Start it with `--require-operator` and the
  check cannot be turned off.
- When the console loses focus or is minimised, every key is masked again.
- On Windows the window is excluded from screenshots, screen recordings and screen sharing.
- Copied keys stay out of Windows clipboard history and cloud clipboard, and clipboard monitors are told
  to skip them. On Linux, clipboard managers get the password hint.
- The clipboard is cleared after 10 to 60 seconds, but only if it still holds the key, so anything you
  copied afterwards is left alone.
- Keys are destroyed 1 to 15 minutes after generation. Ctrl+Shift+X destroys all keys at once, clears the
  clipboard and ends the Windows Hello session.

![Security policy page](docs/screenshots/policy.png)

## What happens in memory

Keys live on their own memory pages, separate from the rest of the program. Those pages are locked in RAM
so they never reach the page file or swap, fenced by guard pages, and encrypted whenever a key is not
being drawn or copied. On Windows that encryption is `CryptProtectMemory`. On Linux it is an AES-256
keystream under a session key held on a separate page.

Revealed keys are drawn character by character from sixteen pre-rendered glyphs. The full key never
exists as text inside the interface toolkit, so it cannot end up in a text cache, the accessibility tree
or a selection.

The program also hardens itself at startup.

On Windows:
- other programs are denied access to its memory
- DLLs load only from System32
- global hooks and AppInit DLLs are blocked
- crash reports leave out the heap
- the binary is built with Control Flow Guard, CET shadow stacks and high-entropy ASLR

On Linux it turns off core dumps, makes itself non-dumpable so ptrace and `/proc/<pid>/mem` are refused,
and sets `no_new_privs`.

[docs/SECURITY.md](docs/SECURITY.md) has the full threat model, including what the console cannot
protect against. An administrator account, for example, can still read any process's memory.

## Self-tests and journal

At startup the console runs known-answer tests for AES-128, AES-256, the key check value and the hex
encoder. It also checks the random number generator for repeated and stuck output and round-trips a value
through the protected memory. If any test fails, generation stays disabled. Every batch gets the same
repeat check on its own output.

The system integrity page lists those results next to every protection the console applied, and says
which ones the platform refused. The session journal records each event in UTC: generation (with key
check values), copies, clipboard clears, destruction and Windows Hello results. The journal never contains
a key and is gone when the console closes.

![System integrity page](docs/screenshots/integrity.png)

## Markings and colour schemes

A classification banner runs above and below the console and is repeated in the window title. The
presets are UNCLASSIFIED, CUI, CONFIDENTIAL, SECRET and TOP SECRET in their usual colours, or you can set
any text and colour from the command line. The marking is a label for the people in the room and does not
change how the console behaves.

There are three colour schemes. Graphite is dark and Paper is light, and by default the console follows
the Windows or desktop setting. Night is black with every element in shades of red, like a red torch, for
dark rooms where operators need to keep their night vision. On Windows 11 the title bar takes the colours
of the scheme and the window border takes the marking colour.

| Paper | Night |
| --- | --- |
| ![Paper scheme](docs/screenshots/console-paper.png) | ![Night scheme](docs/screenshots/console-night.png) |

Buttons, toggles and the sidebar move on springs. Rows slide in when keys are generated, a revealed key
turns over from left to right, and destroyed keys scatter and fade. All of this switches off when "Show
animations in Windows" is off.

## Command line

```
dmr_hex [--marking TEXT] [--marking-color RRGGBB] [--theme dark|light|night|system] [--require-operator] [--self-test]
```

| Option | Effect |
| --- | --- |
| `--marking SECRET` | Sets the banner from a preset name or any text, and locks it for the session |
| `--marking-color 0033A0` | Banner colour for a custom marking |
| `--theme night` | Forces a colour scheme: `dark`, `light`, `night` or `system` |
| `--require-operator` | Makes Windows Hello mandatory |
| `--self-test` | Applies the protections, runs the self-tests, prints a report and exits with 0 on a pass |

A shortcut for a Dutch ministry workstation could look like this:

```
dmr_hex --marking "STG. CONFIDENTIEEL" --marking-color 0033A0 --require-operator
```

| Shortcut | Action |
| --- | --- |
| Ctrl+G | Generate |
| Esc | Mask all keys |
| Ctrl+L | End the Windows Hello session |
| Ctrl+Shift+X | Emergency wipe |

## Building

You need Rust 1.85 or newer.

```sh
cargo build --release
./target/release/dmr_hex --self-test
```

On Windows, build with the MSVC toolchain. `.cargo/config.toml` links the C runtime statically and turns
on Control Flow Guard, CET, high-entropy ASLR and DEP.

On Linux, install the X11, Wayland and OpenGL headers first:

```sh
sudo apt install libxkbcommon-dev libgl1-mesa-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libwayland-dev
```

The Linux build uses full RELRO and a non-executable stack.

GitHub Actions checks formatting, runs clippy and the tests, builds both platforms, runs the self-test on
the release binaries and uploads them with checksums.

The `dev-screenshot` feature lets a development build save a picture of its own window, which is how the
screenshots above were made. Release builds leave it out.

## Source layout

```
src/
├── main.rs        startup hardening, options, self-test mode
├── keymem.rs      locked, guarded, encrypted memory for the keys on screen
├── crypto.rs      generation, key check values, health and known-answer tests
├── clipboard.rs   clipboard isolation and verified clearing
├── journal.rs     session journal
├── config.rs      algorithms, policy, markings, options
├── platform/      Windows and Linux hardening, window styling, Windows Hello
├── app/           console state and pages
└── ui/            colour schemes, icons, widgets, animation
```

## Also in this repository

[docs/README.md](docs/README.md) is a practical guide to configuring a DMR radio: radio IDs, contacts,
channels, zones and private calls.

The interface uses IBM Plex Sans and IBM Plex Mono under the SIL Open Font License
([assets/fonts/OFL.txt](assets/fonts/OFL.txt)).
