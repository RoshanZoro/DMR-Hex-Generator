# Security architecture

This document explains what the console protects key material against, how it does so, and what it cannot
protect against. It is written for the people who approve a tool like this for operational use.

## Assets

- **Key material:** the raw bytes of every generated key, plus the copy kept to check the clipboard.
- **Key associations:** which key ID goes with which key.

KCVs, key IDs, algorithm names and journal entries are not secret.

## Threat model

| Threat | Mitigation | Residual risk |
| --- | --- | --- |
| Weak or predictable keys | Keys come straight from the OS CSPRNG (`ProcessPrng` on Windows, `getrandom(2)` on Linux) into key memory. If the source errors, generation stops and every slot written so far is wiped. Each batch runs repetition and stuck-value health tests. | Depends on the OS CSPRNG. The console is not a FIPS 140-3 validated module. |
| Faulty cryptography or build | Power-on self-tests: AES-128 and AES-256 known answers (FIPS 197 C.1, C.3), KCV and hex known answers, RNG health, secure-memory round trip. A failure disables generation. `--self-test` runs the same checks at deployment. | None beyond the tests' coverage. |
| Another user process reading memory | **Windows:** the process DACL gives the owner only query, terminate and synchronize rights, so read, write, thread creation and handle duplication are denied (verified with `OpenProcess`). **Linux:** `PR_SET_DUMPABLE 0` blocks ptrace and `/proc/<pid>/mem`. | An administrator, SYSTEM / root or the kernel can still read memory. |
| Code injection | **Windows:** AppInit DLLs, global window hooks and legacy IMEs are blocked. DLLs load only from System32, never from the working directory, remote shares or low-integrity locations. Strict handle checks. **Linux:** `no_new_privs`. | A privileged attacker can inject regardless. |
| Exploitation of memory bugs | Rust. **Windows:** Control Flow Guard, CET shadow stacks, high-entropy ASLR, DEP, and the process terminates on heap corruption. **Linux:** full RELRO, non-executable stack, PIE. | Third-party native code: GPU driver, OS libraries. |
| Keys written to swap or the page file | Key pages are locked in RAM (`VirtualLock` / `mlock`). The integrity page shows a warning if the lock is refused. | Hibernation writes all RAM to disk. Use BitLocker / LUKS and disable hibernation on key-generation workstations. |
| Keys in crash dumps | **Windows:** Error Reporting excludes the heap and shows no fault dialog. **Linux:** `RLIMIT_CORE 0`, `MADV_DONTDUMP` and `MADV_WIPEONFORK` on key pages. Keys are sealed at rest (next row). | A kernel or full-memory dump taken by an administrator. |
| Keys found by scanning memory | Each 32-byte slot is sealed at rest. **Windows:** `CryptProtectMemory`, with the key held by the kernel. **Linux:** an AES-256 keystream under a session key on a separate guarded page. A key is unsealed only for the moment it is drawn or copied. | On Linux the session key is in the same process, which raises the cost of scanning but does not stop a full reader. |
| Stray reads and writes inside the process | Keys live on their own pages, fenced by no-access guard pages. At rest the pages are no-access on Linux and read-only on Windows (Windows releases the RAM lock on `PAGE_NOACCESS` pages). They are writable only while a key is in use. | None significant. |
| Key text leaking through the UI toolkit | Keys are never built into a string for display. Sixteen pre-rendered hex glyphs are positioned straight from key memory bytes, so no key reaches the text layout cache, the accessibility tree or selectable text. AccessKit is not compiled in. | The GPU vertex buffer holds glyph positions while a key is visible. |
| Screenshots, screen recording, screen sharing, remote desktop | **Windows:** `WDA_EXCLUDEFROMCAPTURE`, with `WDA_MONITOR` before Windows 10 2004. Keys are masked by default and hidden whenever the window loses focus. | Linux has no per-window capture exclusion. A camera pointed at the screen. |
| Shoulder surfing | Keys are masked. Hold-to-reveal is the default, and keys are hidden on focus loss. | The operator's own surroundings. |
| Unattended console | Operator verification through Windows Hello, with an authorisation window of 30 s to 15 min. Keys are destroyed after 1 to 15 minutes. Emergency wipe. | Linux has no operator verification. Use the OS screen lock. |
| Clipboard exposure | Copied keys carry `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory = 0` and `CanUploadToCloudClipboard = 0` on Windows, and the password-manager hint on Linux. The clipboard is cleared after a delay, only if it still holds the key, and on destroy, wipe and exit. | Any process running as the same user can read the clipboard while the key is on it. The OS and the clipboard library make transient copies that the console cannot wipe. Paste promptly. |
| Persistence | Nothing is written to disk: no settings, journal, logs or temporary files. Policy lasts for the session only. | None. |
| Weak legacy algorithm | ARC4-40 is labelled legacy and the console warns while it is selected. | Use AES wherever the radios support it. |

## Lifecycle of a key

1. **Generation.** The OS CSPRNG writes directly into a memory slot, which is then sealed. A 128-bit
   fingerprint feeds the continuous health test. It is computed from a zeroizing stack copy and wiped
   after the batch.
2. **Display.** The slot is unsealed, its nibbles select pre-rendered glyphs, and it is sealed again in the
   same frame.
3. **Copy.** This requires operator authorisation. The key is unsealed and hex-encoded into a zeroizing
   buffer, then placed on the isolated clipboard. A copy is sealed into the clipboard slot so the clipboard
   can later be cleared only if it still holds the key.
4. **Destruction.** Triggered by the retention timer, Destroy all, Regenerate, emergency wipe, or exit. Each
   slot is overwritten with volatile writes. On exit the whole key memory and the sealing key are overwritten,
   then unlocked and freed.

## Deployment recommendations

- Use a dedicated, fully patched workstation with full-disk encryption and hibernation disabled.
- Set up Windows Hello and start the console with `--require-operator`.
- Set the marking with `--marking` from a managed shortcut so operators cannot change it.
- Check the SHA-256 of the binary against the CI artifact, then run `--self-test` before first use.
- Do not install remote-administration or clipboard-sync tools on the workstation.
- Program the radios promptly after copying. Confirm each radio with its KCV rather than by re-reading the key.

## What this console is not

- It is not a certified cryptographic module, and it is not a substitute for an accredited key management
  system where one is required.
- It does not distribute keys to radios over the air. Radios are programmed with the vendor's software.
