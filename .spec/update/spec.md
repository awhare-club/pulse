# Update

## Requirements

### Requirement: Update on open, only to signed releases

A release build of pulse SHALL, before the test, ask GitHub for the newest release of `awhare-club/pulse` (4 second limit). When that release is newer, pulse SHALL download its `pulse.exe` and `pulse.exe.sig`, verify the Ed25519 signature against the public key built into pulse, and only then replace its own exe (the running one moves to `pulse.exe.old`, deleted on the next start) and run the new one in the same console with the same arguments. Development builds (0.0.0) never update.

Every release SHALL be signed in CI with the private key kept only in the `PULSE_SIGNING_KEY` repository secret; the release script refuses to publish without it.

#### Scenario: Offline or GitHub unavailable

- **WHEN** the check fails or times out
- **THEN** the Update line says it was skipped and why, and the test runs on the current version

#### Scenario: Tampered download

- **WHEN** the downloaded exe or signature does not verify
- **THEN** nothing is replaced, the Update line says the signature does not match, and the test runs on the current version
