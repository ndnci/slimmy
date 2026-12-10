#!/bin/sh
# Lay out one benchmark run in a checkout of the benchmark-results branch.
#
#   publish-benchmarks.sh RESULTS BRANCH_DIR RUN_NAME
#
# RESULTS holds what `slimmy-bench report` and the workflow wrote (REPORT.md, *.json, *.csv,
# *.svg, RUN.json). The run is copied to runs/RUN_NAME/ and replaces latest/; README.md lists
# every run, newest first.
set -eu
results=$1
branch=$2
name=$3
[ -f "$results/REPORT.md" ] || { echo "error: $results/REPORT.md is missing" >&2; exit 1; }

mkdir -p "$branch/runs/$name"
cp -R "$results/." "$branch/runs/$name/"
rm -rf "$branch/latest"
mkdir -p "$branch/latest"
cp -R "$results/." "$branch/latest/"

{
    printf '# Slimmy benchmark results\n\n'
    printf 'Written by the [Benchmarks workflow](https://github.com/ndnci/slimmy/actions/workflows/benchmarks.yml) on GitHub-hosted\n'
    printf 'runners. Each run measures, records the machine it ran on, and reports; nothing is estimated.\n'
    printf 'Shared virtual machines are noisy: compare backends within one run, not runs with each other.\n\n'
    printf -- '- [Latest run](latest/REPORT.md)\n\n## Every run\n\n'
    for dir in $(ls -1 "$branch/runs" | sort -r); do
        printf -- '- [%s](runs/%s/REPORT.md)\n' "$dir" "$dir"
    done
} >"$branch/README.md"
