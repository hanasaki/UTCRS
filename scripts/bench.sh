#!/usr/bin/env bash
# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
# Compare two built binaries against the very same inputs, alternating order.
set -euo pipefail
old=${1:?baseline executable}
new=${2:?revised executable}
plan=${3:?expected tests}
results=${4:?results}
timer=${GNU_TIME:-/usr/bin/time}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
measure(){
  local title=$1 expected=$2 start end rc which i j
  shift 2
  for ((i=0;i<=${SAMPLES:-7};i++)); do
    for j in 0 1; do
      which=$(((i+j)%2))
      local bin=$old
      if ((which)); then bin=$new; fi
      start=$(date +%s%N)
      rc=0
      "$timer" -q -f %M -o "$tmp/rss" "$bin" "$@" >/dev/null || rc=$?
      end=$(date +%s%N)
      [[ $rc == "$expected" ]] || exit 1
      if ((i)); then printf '%s\t%d\t%d\t%s\n' "$title" "$which" "$((end-start))" "$(<"$tmp/rss")"; fi
    done
  done
}
{
  measure 'CLI startup' 0 --version
  measure 'Suite aggregation' 1 report "$plan" "$results"
  measure 'JUnit export' 0 export "$results"
  measure 'Publication' 1 publish "$plan" "$results" "$tmp/output"
} | jq -Rs 'split("\n")|map(select(length>0)|split("\t"))|group_by(.[0])|map({key:.[0][0],value:(group_by(.[1])|map(map([(.[2]|tonumber)/1000000,(.[3]|tonumber)])))})|from_entries'
