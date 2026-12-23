# Benchmark

## Requirement: Plan
A test SHALL be a list of 1 to 12 read sizes, each from 8 bytes to 16 MiB, and a time per size from 1 to 60 seconds. Presets SHALL be Quick (4 KiB, 64 KiB, 1 MiB; 3 s), Standard (4 KiB, 16 KiB, 64 KiB, 256 KiB, 1 MiB; 6 s) and Thorough (64 B to 4 MiB in nine sizes; 15 s). The member MAY toggle sizes and change the time.

## Requirement: Reads
For each size pulse SHALL read for 250 ms without counting, then read for the set time. Each read SHALL use `FLAG_NOCACHE` at a random address inside readable RAM, aligned to the smaller of the size and 4 KiB, with the whole read inside one RAM range. A read that fails SHALL count as failed and add no bytes.

## Requirement: Measures
For each size pulse SHALL report throughput in MiB/s (bytes read over measured seconds), reads per second, failed reads, and latency per read: mean, median, 99th percentile and maximum, in microseconds.

## Requirement: Live progress
While a test runs pulse SHALL report at least five times a second: the size being read, its elapsed and total time, throughput over the last half second, and the run's overall progress.

### Scenario: Stop
- **WHEN** the member stops a running test
- **THEN** reading ends within one read, the sizes already finished are kept as the result, and a size cut short is dropped

## Requirement: One test at a time
Pulse SHALL refuse to start a test while one runs or while no device is connected.
