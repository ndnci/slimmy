---
layout: home

hero:
  name: Slimmy
  text: Build more. Store less.
  tagline: Slimmy finds the dependencies, builds and caches that fill your disk, compresses and deduplicates them where they are, and keeps doing it in the background — without breaking a single tool.
  image:
    src: /mark.svg
    alt: The Slimmy mark

heroActions:
  - theme: brand
    text: Get started
    link: /guide/getting-started
    icon: rocket
  - theme: alt
    text: How it works
    link: /guide/introduction
    icon: settings
  - theme: alt
    text: View on GitHub
    link: https://github.com/ndnci/slimmy
    icon: github

featureCards:
  - icon: search
    link: /guide/ecosystems
    title: Knows your projects
    details: Rust, JavaScript, PHP, Python, C/C++, Android, JVM, Go, .NET, Swift, Zig, Dart, Ruby, Elixir and Docker. Every match rests on a manifest or a marker file, never on a folder name alone.
  - icon: compress
    link: /guide/compression
    title: Transparent compression
    details: node_modules and target/ stay where they are and read the same. Cargo, npm, your IDE and your file watchers never notice — they just take less space.
  - icon: undo
    link: /guide/projects#restoring
    title: Reversible by design
    details: Compression and deduplication can be undone at any time. Nothing is ever deleted unless you choose it, item by item.
  - icon: shield
    link: /architecture
    title: Safe at every step
    details: Copy, verify byte for byte, then swap — with a journal, so a crash or a full disk never loses data. Every block is checked when it is read.
  - icon: docker
    link: /guide/docker
    title: Docker, carefully
    details: Images, containers, volumes and build cache through Docker's own APIs. Volumes are never part of a cleanup, and everything is checked again just before removal.
  - icon: ruler
    link: /benchmarks/
    title: Measured, not promised
    details: Estimates are labelled as estimates; savings are measured on disk after each action. No telemetry, no account.
---
