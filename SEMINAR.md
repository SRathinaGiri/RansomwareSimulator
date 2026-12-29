# Live demonstration script

## Before the audience arrives

1. Copy `demo/ransomware-awareness-simulator.exe` and `demo/GST_Reconciliation_Demo.xlsm` to the presentation laptop's local disk.
2. In Excel, choose File > Options > Trust Center > Trust Center Settings > Macro Settings > **Disable VBA macros with notification**. Without this the yellow “Enable Content” bar does not appear. It is also the safer everyday setting.
3. Open the workbook once and check that the yellow bar appears. Excel remembers a workbook after “Enable Content” is clicked, so keep an unopened copy for the live session. If Windows marks the file as downloaded, Excel blocks macros with a red bar. For this file only, use right-click > Properties > Unblock.
4. Connect the projector, open the simulator, drag it to the projector screen and press F11.

## Simulator keys

| Key | Action |
| --- | --- |
| F11 / Esc | Enter / leave full screen. Presenter controls are hidden in full screen. |
| F2 or Page Down | Next step. Page Down also works from most presentation clickers. |
| F3 | Show or hide “Behind the scenes” |
| F4 | Pause or resume the attack or recovery |
| F9 | Reset |
| F1 | Show or hide the presenter controls |

Every step can also be clicked with the mouse, as a real user would.

## Part 1: the simulator (about 5 minutes)

| Step | Say |
| --- | --- |
| Desktop, then a mail notification slides in | “An ordinary day in a CA office. A mail arrives about an ITC mismatch.” Let people read it. Ask who would open it. |
| Open the mail, then the attachment | Do not mention the warning signs yet. |
| Click the orange button before enabling macros | Excel refuses. “The PC is still safe at this point.” |
| Enable Content, then the orange button | Watch the progress bar and stay silent. Let the audience notice the file names changing. |
| Ransom note | Pause for a few seconds. Then “Check my files” and click a locked file. |
| F2 to restore from backup | “This works only because the backup was offline and tested.” |
| F2 to Red flags, Business impact, Controls | Return to the six moments when the attack could have been stopped. |

## Part 2: the real Excel workbook (about 3 minutes)

1. Open `GST_Reconciliation_Demo.xlsm`. Point to the yellow bar and click Enable Content.
2. Click **Click me for GST Reconciliation**. It takes about 11 seconds.
3. On the ransom note, click **What really happened?** and go through the table.
4. Click **Restore from backup**. The demonstration can be repeated at once.
5. Press Alt+F11 to show that a macro is simply program code inside a workbook.

Tell the audience at the end that both demonstrations were harmless. Do not mail the workbook to people without that explanation.
