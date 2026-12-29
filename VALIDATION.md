# Testing and validation

Verified on Windows 11 on 28 December 2026 with a 1920 × 1080 display and desktop Excel. Formatting, strict Clippy, and all ten tests passed.

| Check | Result |
| --- | --- |
| Full story by mouse | A headless UI test clicks from mail to ransom note, and recovers with the backup and with the key. |
| Full story by keyboard | A headless UI test walks from the desktop to the audit page using F2. |
| Recovery | Both methods restored and verified all 36 samples. |
| Physical file sentinel | Unchanged after simulation, recovery and reset. |
| Full screen | Screen captures updated through the attack, the ransom note and the file view, and after leaving and re-entering. |
| Excel macro | Full run took about 11 seconds. All values, formulas and colours checked were restored. |
| Excel safety | The workbook file was unchanged by a run. Saving while locked was refused. Closing Excel during the ransom note closed cleanly and kept the display settings. |

Not tested: a second monitor or projector, Windows 10, other Excel versions, and antivirus products on other computers.

SHA-256 of `demo/ransomware-awareness-simulator.exe`:

```text
6664c0103ead67ccb747b587e0c16081d01375648e8ea662a8540d1446256d21
```
