# Safety architecture

The application generates thirty-six fixed, fictional samples. Each displayed document starts as text in an in-memory buffer. The Windows-style path and file extensions are display labels. There is no input for selecting paths, opening documents, importing data, or encrypting external bytes. The presenter name is held in memory and is never used as encryption input.

The private encryption function accepts a sample whose plaintext field can be populated only by the built-in catalogue. The simulator constructs a new 256-bit key from the OS random source for every reset. Each sample is sealed once per key with a distinct 96-bit nonce determined by its position in that run. The recovery code either authenticates and decrypts an internal result or clones a sample from the separately allocated backup. Both paths compare every recovered payload against the catalogue before marking it restored. The backup has no mutation interface.

| Area | Implementation |
| --- | --- |
| Host files and persistence | The app reads up to four standard Windows font files, read-only, for a familiar look. It does not open, modify, enumerate or delete any other host file. No session persistence feature is enabled. |
| Networking | The desktop app implements no network requests, remote destinations, or payment flow. The independent static download page uses a normal user-activated link. |
| Countdown | Reaches zero and remains there. Both recovery options remain available and file state is preserved. |
| Operating system | The app uses ordinary windowing and an OS random source. It has no registry writes, privilege escalation, startup registration, propagation, security bypass or process termination logic. |
| Presenter control | The app runs only in its visible window. Escape exits full screen, and Exit closes the app through the normal window mechanism. Closing discards session state. |

The program is designed for demonstrations with its compiled-in data. Automated tests exercise both recovery paths, countdown expiration, and a physical-file sentinel. The sentinel is a regression check, and the fixed sample catalogue and absence of host-file operations are the architectural safeguards.

## Realism and disclosure

The desktop, mail, spreadsheet and file list are drawn inside the app window. The sender uses a reserved `.example` domain, all names and GSTINs are placeholders, and no payment address is shown. “Awareness simulation. No real files affected.” stays visible on the live desktop and on the ransom note.

## Excel workbook

`excel/DemoMacro.bas` is the complete macro module. The workbook adds only two short event handlers, which prevent saving in the locked state and allow clean closing. The code contains no file, network, shell, registry or encryption calls and does not run on opening. It replaces cells in its own sheets with random characters and copies the originals back from a hidden sheet. While the ransom note is showing, Excel is switched to full screen. This is reversed on restore or close.
