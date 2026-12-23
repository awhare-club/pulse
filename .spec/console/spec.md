# Console

## Requirements

### Requirement: One screen, top to bottom

Pulse SHALL be a console program that starts the test as soon as it opens. It SHALL print a header with its version, one line per step (DMA card, Speed test, Throughput test) redrawn in place with a progress bar while the step runs and a tick with a detail when it ends, then the results of both tests with their grades and the PASS or FAIL verdict with the time taken. It SHALL then wait for a key, so a double-clicked `pulse.exe` stays open.

Colours are the awhare forum's: dark, wisteria for GOOD, PASS and progress, rose for BAD and FAIL, no green.
