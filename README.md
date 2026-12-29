![Can your CA firm survive a ransomware attack? A free awareness kit for CA firms.](assets/flyer.png)

![Three steps of the attack: the bait, the click and the shock](assets/attack-steps.png)

# Ransomware awareness kit for CA firms

See how one GST mail can lock a whole office, without risking a single file. This kit was made for the BCAS Tech Tuesdays webinar of 29 December 2026.

## Download

| File | What it is |
| --- | --- |
| [Handout (PDF)](https://github.com/SRathinaGiri/RansomwareSimulator/raw/main/presentation/BCAS_Ransomware_Cybersecurity_CA_Firms_29Dec2026_Handout.pdf) | All 35 slides. **Start here** if you attended the webinar. |
| [Presentation (PowerPoint)](https://github.com/SRathinaGiri/RansomwareSimulator/raw/main/presentation/BCAS_Ransomware_Cybersecurity_CA_Firms_29Dec2026.pptx) | The same slides with speaker notes. Nine are hidden in the slide show to save time. |
| [Simulator (Windows EXE)](https://github.com/SRathinaGiri/RansomwareSimulator/raw/main/demo/ransomware-awareness-simulator.exe) | A realistic office desktop: mail, Excel attachment, attack, ransom note and recovery. |
| [Macro demo (Excel XLSM)](https://github.com/SRathinaGiri/RansomwareSimulator/raw/main/demo/GST_Reconciliation_Demo.xlsm) | A real macro workbook with a “Click me for GST Reconciliation” button. |

## Is it safe?

Yes. The simulator locks 36 make-believe files that exist only in its own memory, and it does not use the internet. The Excel macro changes only its own sheets and then restores them. Details are in [SAFETY.md](SAFETY.md).

The EXE is not digitally signed, so Windows may show a warning. Do not switch off your antivirus for it. You can compare its SHA-256 value with the one in [VALIDATION.md](VALIDATION.md).

## Run the simulator

It needs 64-bit Windows 10 or 11 and no installation or administrator rights. It has been tested on Windows 11.

| Key | Action |
| --- | --- |
| F11 / Esc | Enter / leave full screen |
| F2 | Next step |
| F4 | Pause or resume |
| F9 | Start again |

## Run the Excel demo

1. Open the workbook in desktop Excel and click **Enable Content**.
2. Click **Click me for GST Reconciliation**.
3. On the ransom note, click **What really happened?** and then **Restore from backup**.

If Excel shows a red bar, it has blocked the macro because the file came from the internet. [SEMINAR.md](SEMINAR.md) explains how to allow this one file. Please do not do this for any other file you receive by mail.

## Guides

- [SEMINAR.md](SEMINAR.md): script for running this session in your own office
- [SAFETY.md](SAFETY.md): why the demos are harmless
- [VALIDATION.md](VALIDATION.md): what was tested, and what was not

## Build from source

The simulator is written in Rust. Install stable Rust and the Visual Studio Build Tools (Desktop development with C++), then run:

```bat
rustup target add x86_64-pc-windows-msvc
build.bat
```

The new EXE is placed in `demo`. To run the checks:

```text
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Released under the [MIT licence](LICENSE).
