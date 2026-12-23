# Link

## Requirement: MemProcFS library
Pulse SHALL load `vmm.dll` at runtime from a folder that also holds `leechcore.dll` and `FTD3XX.dll`. It SHALL look in the folder the member chose last, then next to `pulse.exe`. Pulse SHALL be a single exe with no installer. The member SHALL be able to choose another folder; pulse SHALL refuse a folder without `vmm.dll` and SHALL remember the folder it accepts.

## Requirement: Open the device
Connecting SHALL open MemProcFS with `-device <device> -waitinitialize -norefresh`. The device SHALL default to `fpga`; the member MAY type another device string. While connecting the interface SHALL show progress and accept no second connect. A failure SHALL say what to check: the card's USB cable, the device string, and the three DLLs in one folder.

### Scenario: Connected
- **WHEN** MemProcFS opens and reports a memory map with readable RAM
- **THEN** pulse shows Connected, the device, and the target's readable RAM size

### Scenario: No RAM
- **WHEN** the memory map holds no RAM above the first MiB
- **THEN** connecting fails with "The target reported no readable RAM."

## Requirement: Readable RAM
Pulse SHALL read only inside the target's physical memory map, above the first MiB.

## Requirement: Disconnect
Disconnecting SHALL stop a running test first and then close MemProcFS.
