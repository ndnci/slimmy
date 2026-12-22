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

Discarding a store is an interactive per-directory operation. It applies to a directory that is
gone, to one that was made again since (the store is an old copy, and the new directory is never
touched), and to an adoption that stopped after it set the original aside and cannot be finished
because the path is gone or taken. In that last case the confirmation names what is left of the
original, which goes too. Verified mount points, known trash entries, inaccessible paths, protected
directories and other interrupted operations are ineligible, and the refusal says why and which
command to use. A shared store removes only the requested member. If the path changes while the
question is on screen, the answer does not count. Automatic work keeps detached stores.

An old copy can also be restored to a path that does not exist yet: a relocation followed by an
ordinary restore, so an interruption leaves a complete store served at the new path.

What took the place of a mount point can be renamed so that the store is served there again. The
rename swaps it with a new sealed mount point in one step, and nothing is deleted.
