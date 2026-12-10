# Security policy

Slimmy moves, compresses and serves other programs' files, and its daemon runs in the
background with the user's rights. A security problem in it can mean lost or exposed data, so
reports are taken seriously and handled privately.

## Reporting a vulnerability

**Do not open a public issue.** Report it privately through GitHub:
<https://github.com/ndnci/slimmy/security/advisories/new>.

Please include:

* the version (`slimmy --version`) and the platform;
* what an attacker needs (local account, a crafted file, a crafted store…) and what they gain;
* steps to reproduce, ideally in a throwaway directory or virtual machine.

You will get an acknowledgement within five working days. Once the problem is confirmed, a fix
is prepared privately, released, and then disclosed in a GitHub security advisory that credits
you unless you prefer otherwise.

## Supported versions

Slimmy has not had a stable release yet. Until 1.0, security fixes are made on the latest
release only.

## Scope

In scope, among others:

* anything that lets another local user read, change or delete a user's managed files, reach
  the daemon's socket, or make the daemon act for them;
* a crafted store, log or rule file that makes Slimmy, `slimmy-fs` or `slimmy-rescue` crash,
  exhaust memory, write outside where it should, or return wrong file contents without
  reporting an error;
* a way to make an automatic plan delete data, or act outside the approved folders;
* a Docker cleanup removing a volume, a running container's resources, or anything protected.

The threat model, with what Slimmy defends against and what it does not, is in
[docs/security/threat-model.md](docs/security/threat-model.md).

## What Slimmy promises

* The daemon listens on a Unix socket only (mode 0600 in a 0700 directory) and refuses any
  peer that is not its own user. It never opens a network port.
* No telemetry. The only outgoing request is the update check, which runs only when the user
  asks for it or turns it on, and carries no identifier.
* Every stored block is verified against its BLAKE3 hash when it is read.
* Automatic work never deletes anything.
