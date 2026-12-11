<div align="center">

<img src="assets/openicue-256.png" alt="openiCUE logo" width="128" height="128">

# openiCUE

**A tiny, open-source lighting controller for Corsair Vengeance RGB Pro, Pro SL and RS memory on Windows.**

No account, no tray icon, no background bloat: pick an effect, press Apply, close the window.

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white)
![Language](https://img.shields.io/badge/language-Rust-B7410E?logo=rust&logoColor=white)
![Driver](https://img.shields.io/badge/driver-PawnIO%20(signed)-6A5ACD)
![License](https://img.shields.io/badge/license-GPL--2.0-blue)
![Status](https://img.shields.io/badge/status-beta-orange)

</div>

---

## Screenshots

<table>
<tr>
<td width="50%"><img src="docs/images/main.png" alt="openiCUE window with Rainbow wave selected, showing a live preview of 4 sticks and the effect's settings"></td>
<td width="50%"><img src="docs/images/sticks.png" alt="The preview opened to show each stick: two Vengeance RGB RS with 6 LEDs and two Vengeance RGB Pro SL with 10 LEDs"></td>
</tr>
<tr>
<td align="center"><sub>Pick an effect and tune it. The preview shows exactly what the sticks will do.</sub></td>
<td align="center"><sub>Click the preview to see the stick in each slot, here a mixed RS and Pro SL kit.</sub></td>
</tr>
</table>

## Why openiCUE

Vendor RGB suites are large, always running, and want an account. openiCUE does one job:

| | openiCUE |
|---|---|
| **Built-in effects** | Written once to the RAM, which runs them itself. **0% CPU, 0 MB** after you close the window. |
| **Synced and custom effects** | Drawn by a small background engine: about **1.5 MB of memory and 0.8% CPU**. |
| **Window** | Closes fully. No tray icon, no service, no updater. |
| **Logon** | Restores your effect at sign-in, only when one needs the engine. |
| **Dependencies** | Pure Rust plus the Windows API. No runtime, no web view, no telemetry. |

## Features

- **13 effects in one list:** Static, Color shift, Color pulse, Rainbow wave, Color wave, Visor, Rain, Marquee, Rainbow, Sequential, Breathing, Chase and Gradient.
- **Keep sticks in sync:** each stick runs its own timer, so hardware effects drift apart. openiCUE can draw them from one clock instead, and does so by default.
- **Effect settings:** up to 4 colours, speed, brightness, direction and reverse.
- **Resource cost shown up front:** every effect shows its memory and CPU cost before you apply it.
- **Stick details:** click the preview to see each slot's model, LED count and position, with a smooth animation.
- **Mixed kits:** Pro, Pro SL and RS sticks work together, and effects line up across 6-LED and 10-LED sticks.
- **Lights off during sleep:** an option under **Settings**. It works while openiCUE draws the effect: custom effects, or built-in effects kept in sync.
- **Stick order:** Setup lights each stick in turn so you can tell openiCUE which slot is which. Change it later under **Settings → Stick order**.
- **Custom dark installer:** installs, upgrades and uninstalls cleanly, including the driver.

## Supported hardware

### Memory

| Model | Product ID | LEDs | Status |
|---|---|---|---|
| Corsair Vengeance RGB Pro DDR4 | `0x0100`, `0x0101` | 10 | ✅ Tested on real hardware |
| Corsair Vengeance RGB Pro SL DDR4 | `0x0300`, `0x0301` | 10 | ✅ Tested on real hardware |
| Corsair Vengeance RGB RS DDR4 | `0x0400`, `0x0401` | 6 | ✅ Tested on real hardware |
| Other Corsair memory (Dominator, DDR5) | | | ❓ Not detected yet |

### Tested systems

| PC | Sticks | Result |
|---|---|---|
| AMD, Gigabyte B550, Windows 11 | 4 × Vengeance RGB Pro | ✅ Every effect, sync, stick order, restore at logon, installer and uninstaller |
| AMD Ryzen, Windows 11 | 2 × Vengeance RGB RS + 2 × Vengeance RGB Pro SL (mixed kit) | ✅ All 4 sticks detected, every effect works |
| Intel, MSI Z790, Windows 11 | 2 × Vengeance RGB Pro SL | ✅ Both sticks detected, every effect works |

### Chipsets

| | Status |
|---|---|
| AMD (SMBus PIIX4), e.g. B550 | ✅ Tested |
| Intel (SMBus i801), e.g. Z790 | 🚧 Partly tested |

Have a different kit? openiCUE's **Report it** button sends us what we need; see [Contributing](#contributing).

openiCUE writes only to addresses `0x58`–`0x5F`, and only to sticks that pass detection and identification. See [`docs/hardware-findings.md`](docs/hardware-findings.md) for the full test log.

## Installation

There are two ways to get openiCUE:

- **Download:** the [Releases](../../releases) page has `openiCUE-Setup.exe`, built from the tagged source by [GitHub Actions](.github/workflows/release.yml). Each release lists its SHA-256. Early releases are **unsigned pre-releases**, so Windows SmartScreen warns before running them: click **More info → Run anyway**. Signed releases will follow (see [Code signing policy](#code-signing-policy)).
- **Build it yourself:** follow [Building from source](#building-from-source), steps 1–4, and use `target\release\openiCUE-Setup.exe`.

Then:

1. Run `openiCUE-Setup.exe` and click **Install**. Setup asks for administrator rights, because the SMBus driver needs them.
2. Follow the stick order step, then open **openiCUE** from the Start menu.

To uninstall, use **Settings → Apps** in Windows. This removes openiCUE, its logon task and its settings.

## Before you use it

Corsair only supports its own iCUE software. openiCUE is an independent alternative, so read this first.

**Use one RGB app at a time.** The RAM's lighting controllers share a bus with other software. If two RGB apps write to them at once, the lighting can freeze. Before using openiCUE, fully quit, and turn off at startup:

- iCUE
- SignalRGB and OpenRGB
- Your motherboard's RGB app, such as Armoury Crate, RGB Fusion or Mystic Light

openiCUE takes the shared system bus lock before every transfer, so tools that also take it, such as HWiNFO, can keep running. It only sends standard lighting commands and never changes the memory's firmware.

**If the lighting freezes:**

1. Shut Windows down fully: hold **Shift** while you click **Shut down**. A normal shutdown with Fast Startup on, or a restart, can keep the controllers in their frozen state.
2. Switch the PC off at the power supply for about 10 seconds, then start it again.
3. Open openiCUE and apply your effect again.
4. If it's still stuck, update the memory's firmware with iCUE, then uninstall iCUE again.

## How it works

```
 openicue.exe ──Apply──▶ built-in effect ──▶ RAM runs it on its own (window can close)
      │
      └──────Apply──▶ openicue-engine.exe ──10 fps──▶ RAM   (synced / custom effects)
                              ▲
             logon task ──────┘  (--restore)
```

- **Driver:** openiCUE talks to the SMBus through [PawnIO](https://github.com/namazso/PawnIO), a signed, open-source kernel driver that runs small verified modules. openiCUE ships no driver of its own.
- **Protocol:** effect writes match [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB)'s Corsair Vengeance Pro implementation byte for byte.
- **Bus safety:** every transfer holds the system-wide SMBus mutex shared with other RGB and monitoring tools.

## Security

openiCUE runs with administrator rights and talks to a kernel driver, so it's built defensively:

- Settings live in `C:\ProgramData\openiCUE`, and the folder is checked to be writable by admins only.
- The engine's named lock and stop event are owner-checked, so another program can't hijack them.
- Setup is protected against DLL planting, and verifies the bundled PawnIO installer by SHA-256 and Authenticode before running it.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org). *(Applied for; until it's approved, releases are unsigned pre-releases.)*

- **Builds:** every release is built from a version tag by the [release workflow](.github/workflows/release.yml) on GitHub-hosted runners. Only openiCUE's own files are signed (`openicue.exe`, `openicue-engine.exe` and `openiCUE-Setup.exe`). The bundled PawnIO installer is signed by its own author and is never re-signed.
- **Committers and reviewers:** [ShehanEk](https://github.com/ShehanEk). Changes from other contributors are reviewed before they're merged.
- **Approvers:** [ShehanEk](https://github.com/ShehanEk) approves every signing request by hand.

### Privacy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

openiCUE has no network code. The only time anything leaves your PC is when you press **Report it** for an unsupported stick: openiCUE copies a short report to your clipboard and opens a GitHub issue form in your browser, and nothing is sent unless you paste it and submit the issue yourself. That issue is then public on GitHub, under [GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).

Found a security issue? Please report it privately rather than opening a public issue.

## Building from source

### Requirements

| | |
|---|---|
| **Windows** | 10 or 11, 64-bit |
| **Rust** | Stable, MSVC toolchain (tested with Rust 1.99). Install it from [rustup.rs](https://rustup.rs). |
| **C++ build tools** | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**, for the MSVC linker and the Windows SDK. The Rust installer offers to add them. |
| **Git** | To clone the repository. |

The only Rust dependency is [`windows-sys`](https://crates.io/crates/windows-sys), and the bundled PawnIO installer is already in the repository, so nothing else needs downloading.

### Build

Run these from **PowerShell** or **Command Prompt**, not Git Bash (see [Troubleshooting](#troubleshooting)).

1. Clone the repository:
   ```powershell
   git clone https://github.com/ShehanEk/openiCUE.git
   cd openiCUE
   ```
2. Run the tests. They need no hardware and no admin rights:
   ```powershell
   cargo test --workspace
   ```
3. Build the window and the engine. They are written to `target\release\openicue.exe` and `openicue-engine.exe`:
   ```powershell
   cargo build --release -p openicue -p openicue-engine
   ```
4. Build the installer. The script runs step 3 first, then embeds both programs and the bundled PawnIO installer into `target\release\openiCUE-Setup.exe`:
   ```powershell
   .\scripts\build-setup.ps1
   ```

### Run your build

Pick one:

- **With your own installer:** run the `openiCUE-Setup.exe` you built in step 4. You get everything: the PawnIO driver, the Start menu entry and restore at logon.
- **Without any installer:** install the PawnIO driver from its official site, [pawnio.eu](https://pawnio.eu), then run `target\release\openicue.exe`. Effects work the same, but there's no Start menu entry, and synced or custom effects don't come back after you sign in.

Either way:

- **Admin rights:** the window always asks for them, because the RAM is reached through a kernel driver.
- **Close it before rebuilding:** Windows locks a running program's file.

### The three binaries in this repository

Everything openiCUE runs is built from this source, except three files from the [PawnIO](https://github.com/namazso/PawnIO) project, which openiCUE can't build itself:

| File | What it is |
|---|---|
| `crates/setup/payload/PawnIO_setup.exe` | The official, unmodified PawnIO 2.2.0 installer, signed by its author. Setup checks its SHA-256 and signature before running it. |
| `crates/core/modules/SmbusPIIX4.bin` | PawnIO's SMBus module for AMD, which PawnIO itself verifies before loading it. |
| `crates/core/modules/SmbusI801.bin` | PawnIO's SMBus module for Intel, verified the same way. |

To check the installer yourself, both commands should match:

```powershell
Get-FileHash crates\setup\payload\PawnIO_setup.exe   # 1F519A22E47187F70A1379A48CA604981C4FCF694F4E65B734AAA74A9FBA3032
Get-AuthenticodeSignature crates\setup\payload\PawnIO_setup.exe   # Status: Valid
```

### Developer tools

These need no hardware and no admin rights, except `openicue-hwtest`.

| Command | What it does |
|---|---|
| `cargo run -p openicue --example snapshot -- <folder>` | Draws the window's screens to BMP files, for checking the UI against the design. |
| `cargo run -p openicue --example clipcheck` | Puts a sample unsupported-stick report on the clipboard with the app's own copy code. It replaces what's on your clipboard. |
| `cargo build --release -p openicue-hwtest` | Builds the hardware test tool. Run it from an admin terminal; `detect`, `info` and `idblock` only read. |

### Troubleshooting

| Problem | Fix |
|---|---|
| Linking fails in Git Bash, for example `link: extra operand` | Git Bash's own `link` command hides the MSVC linker. Use PowerShell or Command Prompt. |
| `Access is denied. (os error 5)` during a release build | openiCUE or its engine is running. Close the window and press **Stop** on any running effect, then build again. |
| PowerShell won't run `build-setup.ps1` | Run `powershell -ExecutionPolicy Bypass -File .\scripts\build-setup.ps1` instead. |
| `link.exe not found` or missing Windows SDK headers | Install the Visual Studio Build Tools with **Desktop development with C++**. |

### Project layout

| Crate | Purpose |
|---|---|
| `crates/core` | Protocol, effects, settings, PawnIO and SMBus access |
| `crates/app` | The window (`openicue.exe`) |
| `crates/engine` | Background engine for synced and custom effects |
| `crates/gdi` | Shared GDI+ drawing |
| `crates/setup` | The installer |
| `crates/hwtest` | Developer CLI for step-by-step hardware tests (not shipped) |

## Roadmap

- [ ] Code-signed releases (applied to SignPath Foundation)
- [ ] Full Intel testing
- [ ] More Corsair memory models

See [`docs/roadmap.md`](docs/roadmap.md) for status and design decisions.

## Contributing

Issues and pull requests are welcome.

**Unsupported RAM:** when openiCUE finds a Corsair stick it doesn't support yet, it leaves that stick alone and shows **Report it** under the preview. The button shows the report first, then copies it and opens a GitHub issue form in your browser, where you paste it. Nothing is sent without you, and openiCUE itself never connects to the internet. Your sticks' serial numbers are left out: the report only includes the vendor, product ID, firmware and protocol openiCUE needs to add support.

Developers can also read the same details with `openicue-hwtest idblock`, run from an administrator terminal. `idblock` only reads, and changes no lighting. Build the tool with `cargo build --release -p openicue-hwtest`.

## Acknowledgements

- [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB): protocol research for Corsair Vengeance RGB Pro.
- [PawnIO](https://github.com/namazso/PawnIO) by namazso: the signed driver openiCUE builds on. It is bundled unmodified under GPL-2.0; see [`crates/setup/payload`](crates/setup/payload).

## License

openiCUE is free software, licensed under the [GNU General Public License v2.0](LICENSE).

---

<sub>openiCUE is an independent project. It is not affiliated with, endorsed by or sponsored by Corsair. Corsair, iCUE and Vengeance are trademarks of Corsair Memory, Inc. Use at your own risk.</sub>
