# Ransomware Awareness Simulator

An offline Windows desktop demonstration for Chartered Accountants. Explore twelve fictional accounting and audit documents, see how a ransomware incident interrupts work, and compare recovery with a decryption key and an offline backup.

## Run the demonstration

Launch `ransomware-awareness-simulator.exe` in a normal Windows 10 or 11 x64 user session. No administrator privileges or runtime installation should be needed for the static CRT build. The presenter name and theme can be changed in the toolbar. Press Escape to leave full screen. Use Emergency exit or the normal window close control to end the presentation.

At 1×, the attack takes about ten seconds and recovery takes about four seconds. Use Reset demonstration before trying the other recovery method. Reset clears the simulated incident, calculator edits, speed, and technical panel. It retains the current presenter name, theme, and presentation mode for the session.

The supplied EXE was cross-compiled for Windows x64 and staged in `web/`. See the validation report for the checksum and test limits.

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

See [the five-minute presenter script](SEMINAR.md), [safety architecture](SAFETY.md), and [validation report](VALIDATION.md).
