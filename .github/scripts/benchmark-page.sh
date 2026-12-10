#!/bin/sh
# Turn the latest published benchmark run into a page of the documentation site.
#
#   benchmark-page.sh LATEST_DIR DOCS_DIR
#
# LATEST_DIR is latest/ of the benchmark-results branch. Writes DOCS_DIR/benchmarks/results.md
# and copies the charts to DOCS_DIR/public/benchmarks/. Without a run, the committed page that
# says so stays as it is.
set -eu
latest=$1
docs=$2
[ -f "$latest/REPORT.md" ] || { echo "No published benchmark run; the results page stays empty."; exit 0; }

mkdir -p "$docs/public/benchmarks"
charts=""
for chart in storage build-performance; do
    if [ -f "$latest/$chart-light.svg" ] && [ -f "$latest/$chart-dark.svg" ]; then
        cp "$latest/$chart-light.svg" "$latest/$chart-dark.svg" "$docs/public/benchmarks/"
        charts="$charts
![Benchmark chart: $chart](/benchmarks/$chart-light.svg){.sl-light-only}
![Benchmark chart: $chart](/benchmarks/$chart-dark.svg){.sl-dark-only}
"
    fi
done
run=""
if [ -f "$latest/RUN.json" ]; then
    url=$(sed -n 's/.*"run": "\(.*\)".*/\1/p' "$latest/RUN.json")
    runner=$(sed -n 's/.*"runner": "\(.*\)".*/\1/p' "$latest/RUN.json")
    finished=$(sed -n 's/.*"finished_at": "\(.*\)".*/\1/p' "$latest/RUN.json")
    commit=$(sed -n 's/.*"commit": "\(.*\)".*/\1/p' "$latest/RUN.json")
    run="Measured on $finished by [this workflow run]($url) at commit \`$(printf %.12s "$commit")\`, on a $runner."
fi

{
    printf -- '---\ntitle: Benchmark results\n---\n\n# Benchmark results\n\n'
    printf '::: info Where these numbers come from\n%s\n' "$run"
    printf 'GitHub-hosted runners are shared virtual machines: their timings are noisy. Compare\n'
    printf 'backends within this run; do not compare it with another machine. Every run, with its raw\n'
    printf 'files, is on the [benchmark-results branch](https://github.com/ndnci/slimmy/tree/benchmark-results).\n:::\n'
    printf '%s\n' "$charts"
    # The report's own title is replaced by the one above.
    sed '1{/^# /d}' "$latest/REPORT.md"
} >"$docs/benchmarks/results.md"
echo "Wrote $docs/benchmarks/results.md"
