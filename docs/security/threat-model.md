# Threat model

This page lists what Slimmy protects, against whom, how, and where its protection ends. It is
meant to be read by people deciding whether to trust Slimmy with their files, and by people
looking for weaknesses.

## What is protected

1. **The content of your files**: never lost, never silently altered, never readable by
   someone who could not read it before.
2. **Their availability**: a folder Slimmy manages stays usable, including when Slimmy
   crashes, is stopped or is uninstalled.
3. **Your Docker data**: volumes and anything in use or protected are never removed.
4. **The rest of the system**: Slimmy does not gain or use privileges, and does not open the
   machine to the network.

## Trust boundaries

| Actor | Trusted? | Notes |
|---|---|---|
| You, the user running Slimmy | Yes | Slimmy acts with your rights and on your decisions. |
| Root | Yes | Root can do anything on the machine; Slimmy does not try to defend against it. |
| Other local users | **No** | They must not read, change or influence your managed files or your daemon. |
| Programs running as you | Yes, as far as Unix allows | Any program running as you can already read and change your files. Slimmy does not add a barrier between your own processes. |
| Files on disk (stores, logs, rule files, `daemon.json`) | **No** | They may be damaged by hardware, a crash, or crafted by someone. |
| GitHub's release list and downloads | Partly | Trusted as the place releases are published; a download is checked against the release's `SHA256SUMS`. |
| The Docker daemon's answers | Partly | Trusted to describe Docker's state; never trusted to authorize deleting a volume. |

## Threats and defences

### Another local user reaches your daemon

The socket lives in a folder of mode `0700`, the socket itself is `0600`, and the daemon checks
each peer's user id with `SO_PEERCRED` / `getpeereid`, closing any connection that is not from
its own user. There is no network listener. **Residual risk:** none known beyond the kernel's
own guarantees.

### Another local user reads a managed folder

Stores live in folders only you can enter (mode `0700`: the data folder, `stores/`, each
store's container, and `<mount>/.slimmy-<uid>/stores` on other volumes); the FUSE mount does not use `allow_other`, so the kernel denies other users' access through the
mount; inside the store, permission bits are checked by the kernel (`default_permissions`).
**Residual risk:** POSIX ACLs on the original folder are not reproduced; a folder that relied on
an ACL to grant someone else access loses it (they lose access, they do not gain it).

### Damaged or crafted store data

Block headers carry their own checksum, every block is checked against its BLAKE3 hash after
decompression, block sizes are bounded (1 MiB), and log records carry a checksum. A reader
stops at the first damaged log record and reports damaged blocks as errors (`EIO`, or zeros
plus a "damaged" report in `slimmy-rescue`). **Residual risk:** someone able to write your
store can also write your files directly; the checksums detect damage, they are not a
signature.

### A crash, a power cut or a full disk during a migration

Copy → verify → swap, with a durable journal written before each step, and recovery at the
next start. The original is removed only after the store has been compared with it byte for
byte and is serving the path. Between the two renames, the path is a sealed placeholder, never
an empty folder. A reserve of free space is kept on the volume. **Residual risk:** writes not
yet flushed by programs (as on any filesystem) can be lost in a power cut.

### Moving a folder from under a running program

Before adopting, restoring or deleting, Slimmy lists processes with a working folder, an open
file or a mapped file inside; any match refuses the operation. A tree that changes while it is
copied aborts the adoption. **Residual risk:** where other users' processes cannot be
inspected, or on platforms without a reliable listing, Slimmy cannot prove a folder idle; it
then requires your explicit `--assume-idle`.

### Deleting the wrong thing

Automatic plans cannot contain deletions (enforced in the planner and tested). A deletion is
offered only for folders an adapter recognizes on evidence (manifest plus markers), that are
regenerable, cold, idle, yours, not protected, not a Git repository, and not linked into from
elsewhere; all of this is checked again just before deleting. `--yes` never selects a deletion.
Symbolic links are never followed.

### Docker cleanup removes something needed

Volumes are never part of a cleanup and can only be removed by name. Images in use (even by a
stopped container), running containers, networks in use, built-in networks, labelled, pinned
and Compose-protected resources, recent resources, rollback images and Coolify's resources are
protected. Every resource is re-checked against fresh data right before removal, and Docker's
own `409 Conflict` is respected. **Residual risk:** an image you need but that nothing uses and
nothing protects can be removed; it can be pulled or rebuilt, and `docker cleanup --dry-run`
shows the list first.

### Crafted rule files

Rule files are validated: no absolute patterns, no `..`, no match on a name alone, markers
required. A rule can only make Slimmy *recognize* a folder; every other protection still
applies. **Residual risk:** a malicious rule file in your own configuration folder could make
Slimmy propose compressing folders you did not expect; anyone who can write there can already
change your files.

### Malicious `daemon.json`

Slimmy merges its keys into the existing file, refuses a file that is not a JSON object, keeps
a backup and validates the result with `dockerd --validate` when available. It never restarts
Docker.

### A tampered update

The [update check](../guide/updating.md) asks GitHub's API for the list of releases over HTTPS
(TLS 1.2 or later, HTTPS only, even across redirects) and runs only when you ask for it or
turn it on. Installing an update is always your decision. The install script of the new
version is fetched from the repository at that version's tag, and it checks the archive
against the release's `SHA256SUMS` before writing anything. Packages are never installed by
Slimmy: it prints the command and you run it. Every release artifact carries a build
provenance attestation, which `gh attestation verify <file> --repo ndnci/slimmy` checks.
**Residual risk:** the checksums come from the same release as the archive, so they catch a
damaged download, not a compromised GitHub account or repository; verify the attestation, or
install from a package, if that matters to you.

### Denial of service

A protocol line over 64 MiB is rejected. Background work pauses under load, on battery and
when memory is short. **Residual risk:** a very large or deep folder tree makes scans long;
they can be paused or cancelled at any folder boundary.

## Out of scope

* Root, the kernel, the FUSE implementation and the filesystem itself.
* Physical access to an unlocked session.
* Confidentiality of data at rest: stores are compressed, **not encrypted**. Use disk
  encryption.
* Programs running as your user: they can already read and change your files.
