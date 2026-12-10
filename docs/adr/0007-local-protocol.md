# 0007 — Local protocol

**Status:** accepted

## Context

The CLI and the desktop talk to the daemon. The channel must not expose a user's files to
other local users or to the network, and must survive mismatched versions during upgrades.

## Decision

* A Unix domain socket in the user's runtime directory, mode 0600 inside a 0700 directory. No
  TCP port, ever.
* The kernel reports the peer's identity; any peer other than the daemon's own user is refused
  before a request is read.
* One JSON document per line in each direction. Requests carry an id; the daemon answers with
  any number of events and exactly one final message per id; requests can be cancelled by id.
* Versioned: the client states its protocol version; both sides refuse a version they do not
  know.

## Consequences

* Easy to debug with standard tools, easy to implement in other languages.
* Windows needs a named-pipe transport; it is not implemented yet, and the CLI works directly
  through the engine where the daemon is unavailable.
