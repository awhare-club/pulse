# Specs

One folder per capability. Each `spec.md` states what pulse does, as requirements with scenarios. Code follows these files; change the spec first when intent changes.

| capability | what it covers |
| --- | --- |
| `update` | checking GitHub, verifying the signature, replacing the exe |
| `device` | finding MemProcFS, opening the FPGA card, the target's readable RAM |
| `test` | the speed test, the throughput test, grades and the verdict |
| `console` | what is printed, and waiting for a key |
