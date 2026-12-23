# awhare pulse

A quick read test of the DMA card, for the second PC. Read only: nothing is written to the gaming PC.

1. Put `vmm.dll`, `leechcore.dll` and `FTD3XX.dll` (MemProcFS) next to `pulse.exe`.
2. Run `pulse.exe`. It opens the card, runs a speed test and a throughput test, and prints GOOD / OK / BAD for each and PASS or FAIL overall.
3. Press any key to close.

Pulse updates itself when it opens: it downloads the newest release and installs it only if its signature checks out. Offline, it just runs.

Development: see [AGENTS.md](AGENTS.md).
