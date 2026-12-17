# 0016 — Recover detached stores through explicit commands

Status accepted.

The recorded path can become stale when a project moves, goes to the trash, or is removed.
The store can still contain its only complete copy. Keep the store available for recovery
and report the path's state. Search approved directories or directories named by the user
for matching sealed mount points. Filesystem identity is an optional field in
`ORIGIN.json`. Legacy records can offer path matches for manual review.

Relocation requires a destination selected by the user. It never writes over a regular
directory. A relocation record lets repair finish the metadata change before it resumes
an interrupted adoption or mounts the store. A relocation only changes the registration
and mount point. Existing store files and the identity of a shared member stay in place.

Discarding a missing directory's store is an interactive per-directory operation.
Verified mount points, known trash entries, inaccessible paths, protected directories, and interrupted
operations are ineligible. A shared store removes only the requested member. Automatic
work keeps detached stores.
