# Safety architecture

The application generates twelve fixed, fictional samples. Each displayed document starts as text in an in-memory buffer. The Windows-style path and file extensions are display labels. There is no input for selecting paths, opening documents, importing data, or encrypting external bytes. The presenter name is held in memory and is never used as encryption input.

The private encryption function accepts a sample whose plaintext field can be populated only by the built-in catalogue. The simulator constructs a new 256-bit key from the OS random source for every reset. Each sample is sealed once per key with a distinct 96-bit nonce determined by its position in that run. The recovery code either authenticates and decrypts an internal result or clones a sample from the separately allocated backup. Both paths compare every recovered payload against the catalogue before marking it restored. The backup has no mutation interface.

| Area | Implementation |
| --- | --- |
| Host files and persistence | Application code does not open, modify, enumerate or delete host files. No session persistence feature is enabled. |
| Networking | The desktop app implements no network requests, remote destinations, or payment flow. The independent static download page uses a normal user-activated link. |
| Countdown | Reaches zero and remains there. Both recovery options remain available and file state is preserved. |
| Operating system | The app uses ordinary windowing and an OS random source. It has no registry writes, privilege escalation, startup registration, propagation, security bypass or process termination logic. |
| Presenter control | The app runs only in its visible window. Escape exits full screen, and Emergency exit closes the app through the normal window mechanism. Closing discards session state. |

The program is designed for demonstrations with its compiled-in data. Automated tests exercise both recovery paths, countdown expiration, and a physical-file sentinel. The sentinel is a regression check, and the fixed sample catalogue and absence of host-file operations are the architectural safeguards.
