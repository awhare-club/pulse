# Test

## Requirements

### Requirement: Speed test

Pulse SHALL read 4 KiB at random page-aligned addresses inside readable RAM, one read at a time, for 5 seconds after an uncounted 0.3 second warm-up. It SHALL report reads per second, total reads, failed reads with their share, and the fastest, average and slowest successful read.

### Requirement: Throughput test

Pulse SHALL then read 150,000 pages straight through readable RAM in page-aligned blocks of at most 256 pages, starting over at the first range if the target has fewer pages. It SHALL report MB/s (1,000,000 bytes of pages that arrived per second) and failed pages with their share.

### Requirement: Grades and verdict

Each test SHALL get a grade. A test whose failed share is above 1% is BAD.

| test | GOOD | OK | BAD |
| --- | --- | --- | --- |
| speed | ≥ 4,000 reads/s | ≥ 2,000 reads/s | below |
| throughput | ≥ 150 MB/s | ≥ 80 MB/s | below |

The verdict SHALL be PASS when no test is BAD, otherwise FAIL.

#### Scenario: Every read fails

- **WHEN** the card opens but no read succeeds
- **THEN** pulse stops with FAIL and says the card could not read the target's memory
