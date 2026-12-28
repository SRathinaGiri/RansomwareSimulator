# Testing and validation

Verified on Linux x86-64 with Rust 1.101.0. `cargo fmt`, `cargo fmt --check`, strict Clippy across all targets, and `cargo test --locked` completed successfully. Eight tests passed with no failures or skips.

| Check | Result |
| --- | --- |
| Catalogue | Twelve distinct, non-empty documents with JSON metadata. |
| AES-256-GCM | Sample round-trip succeeded. Authentication rejected an incorrect key. |
| Presenter sequence | Attack advanced in order. Pause held progress and resume continued at the configured speed. |
| Recovery | Both methods restored and verified all twelve samples. |
| Reset | Cleared the incident, progress, pause, countdown and encrypted buffers. |
| Countdown | Stopped at zero and preserved both recovery options. |
| Business impact | Verified productivity, revenue, total excluding ransom and Indian currency grouping. |
| Physical file sentinel | Content and directory listing were unchanged after simulation, recovery and reset. |
| HTML | Checked the default download link, applied a local relative override, and rejected absolute and protocol-relative-style overrides using Node. |

## Windows release executable

Cross-compiled on Linux using `cargo zigbuild --locked --release --target x86_64-pc-windows-gnu` with Zig 0.14.1. The staged 4.8 MiB file is a PE32+ x86-64 Windows GUI executable. Import inspection showed Windows system libraries, including the Universal CRT shipped with Windows 10 and 11, and no MinGW or Visual C++ redistributable DLL imports.

SHA-256 for the staged EXE:

```text
ab9463780a78dfee833035efb9001be5d6295cb97bd4f6214eb1c3377eb6aa2a
```

Native Windows launch, visual presentation, browser download interaction and execution of the MSVC batch build were outside the Linux validation run.
