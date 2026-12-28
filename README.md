# Ransomware Awareness Simulator

An offline demonstration for Chartered Accountants, in two parts:

- **Simulator** (`web/ransomware-awareness-simulator.exe`): a realistic office desktop. A GST mail arrives, its Excel attachment is opened, macros are enabled, and 36 fictional files are locked before a ransom note takes over. Recovery, red flags, business impact and audit controls follow.
- **Excel workbook** (`excel/GST_Reconciliation_Demo.xlsm`): a real macro workbook with a “Click me for GST Reconciliation” button. The macro changes only its own sheets and restores them.

Neither part touches real files. See [the presenter script](SEMINAR.md) for setup, keys and talking points.

## Seminar slides

From the BCAS Tech Tuesdays webinar, 29 December 2026:

- [Handout (PDF)](presentation/BCAS_Ransomware_Cybersecurity_CA_Firms_29Dec2026_Handout.pdf): all 35 slides, for reading and follow-up.
- [Presentation (PowerPoint)](presentation/BCAS_Ransomware_Cybersecurity_CA_Firms_29Dec2026.pptx): with speaker notes. Nine slides are hidden in the slide show to save time.

## Run the demonstration

Launch the EXE in a normal Windows 10 or 11 x64 session. No administrator rights are needed. Press F11 for full screen, F2 for the next step, F9 to reset and Esc to leave full screen. At 1×, the attack takes about ten seconds and recovery about four.

## Rebuild the workbook

`python excel/build_workbook.py` creates the workbook from the readable source in `excel/DemoMacro.bas`. It needs desktop Excel, pywin32, and Excel's “Trust access to the VBA project object model” option during the build. Switch that option off afterwards.

## Build on Windows

Install stable Rust with Cargo, Visual Studio Build Tools with the Desktop development with C++ workload, and a Windows SDK on the build machine. The default Rust target for this build is `x86_64-pc-windows-msvc`. From a Developer Command Prompt at the repository root:

```bat
rustup target add x86_64-pc-windows-msvc
build.bat
```

The script builds an optimised release with the static C runtime and stages the EXE beside `web/index.html`. For distribution, copy the executable directly or serve the two files from the same static directory. The page uses its relative link by default. To point to a different file, edit the link's `href` or set `downloadPath` in the embedded script to a relative path such as `./downloads/ransomware-awareness-simulator.exe`. Visitors initiate the download and open the program separately. The executable itself runs offline.

```text
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

See [the presenter script](SEMINAR.md), [safety architecture](SAFETY.md), and [validation report](VALIDATION.md).
