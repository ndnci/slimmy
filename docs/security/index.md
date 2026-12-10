# Security

Slimmy moves, compresses and serves other programs' files, and its daemon runs in the
background with your rights. This section says what it does to stay safe, and how to report a
problem.

## Reporting a vulnerability

**Do not open a public issue.** Report it privately through
[GitHub security advisories](https://github.com/ndnci/slimmy/security/advisories/new), with the
version (`slimmy --version`), the platform, what an attacker needs and what they gain, and
steps to reproduce — ideally in a throwaway folder or virtual machine.

You get an acknowledgement within five working days. A confirmed problem is fixed privately,
released, then disclosed in an advisory that credits you unless you prefer otherwise. Until
1.0, fixes are made on the latest release only. The full policy is
[SECURITY.md](https://github.com/ndnci/slimmy/blob/main/SECURITY.md).

## What Slimmy promises

* **No privileges.** Everything runs as your user. Slimmy never asks for root and never
  changes system configuration.
* **No network.** The daemon listens on a Unix socket only (mode `0600` in a `0700` folder) and
  refuses any peer that is not its own user. There is no telemetry. The only outgoing request
  is the [update check](../guide/updating.md#what-the-check-sends), off unless you run it or turn it on
  (the desktop's first-run guide offers to).
* **Your files stay yours.** A managed folder is mounted without `allow_other`: other users
  and root's processes cannot open it through the mount.
* **Integrity.** Every stored block is checked against its BLAKE3 hash each time it is read;
  damage is an error, never wrong data.
* **No silent deletion.** Automatic work never deletes. Deletions are explicit, per item, and
  checked again right before they happen.
* **Crash safety.** Every operation that moves files is journaled; a crash leaves the old or
  the new state, never a mix.
* **Docker restraint.** Volumes are never part of a cleanup, resources in use or protected are
  re-checked right before removal, and Docker's refusals are respected.

## Supply chain

* Dependencies are checked with `cargo deny` (licences, advisories, yanked crates, sources:
  crates.io only, no Git dependencies) on every change.
* `Cargo.lock` is committed and release builds use `--locked`.
* Releases publish `SHA256SUMS`, an SBOM and build provenance attestations; the install
  script refuses an archive whose checksum does not match.
* Release packages are built by CI from a version tag and drafted automatically, but only a
  maintainer publishes them. CI jobs that check changes have a read-only token.
* `unsafe` code is limited to operating-system calls, each one justified by a `// SAFETY:`
  comment.

See the [threat model](./threat-model.md) for what Slimmy defends against, and what it does
not.
