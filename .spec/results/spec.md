# Results

## Requirement: Table
After a test pulse SHALL show one row per size: size, throughput, reads per second, mean and 99th percentile latency, failed reads, and the change in throughput against the last run with the same size.

## Requirement: Copy
Copy SHALL put a plain-text summary on the clipboard: device, date, time per size, and one line per size with throughput, reads per second and mean latency.

## Requirement: Export
Export SHALL save the run as JSON or CSV to a file the member picks. CSV SHALL have one row per size with a header row.
