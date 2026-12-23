# Device

## Requirements

### Requirement: Open the card without questions

Pulse SHALL load `vmm.dll` from the folder `pulse.exe` runs from and open MemProcFS with the device `fpga`. It SHALL NOT ask for a folder or a device string. It SHALL only ever read the target's memory, and only physical RAM from the target's own memory map above the first MiB.

#### Scenario: MemProcFS missing

- **WHEN** `vmm.dll` is not next to `pulse.exe`
- **THEN** pulse says which folder the three DLLs belong in, and waits for a key

#### Scenario: Card not answering

- **WHEN** MemProcFS cannot open the card
- **THEN** pulse says to check the card is plugged in and powered, with MemProcFS's error, and waits for a key
