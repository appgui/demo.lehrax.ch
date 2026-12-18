#!/usr/bin/env -S just --justfile
# The recipes the framework and its applications share, so that each means the same everywhere.
# Whoever imports this file provides `_clippy`, its clippy runs for every platform it has.

import "secrets.just"

# The Windows program that any machine builds: no Windows SDK is needed for the GNU one.
windows_target := "x86_64-pc-windows-gnu"

# Everything CI checks, the cheap checks first: advisories, then lint, then the tests.
verify: audit lint test

# Secrets, formatting, and clippy for every platform the project has.
[script]
lint: secrets _lint_policy
  #!/usr/bin/env sh
  # A project without a dprint configuration has no such files to check.
  for config in dprint.json dprint.jsonc .dprint.json .dprint.jsonc; do
    if [ -f "$config" ]; then
      dprint check
      break
    fi
  done
  cargo fmt --all -- --check
  '{{just_executable}}' _clippy

# Fails when the lint policy has been loosened or left out.
_lint_policy:
  #!/usr/bin/env sh
  # The policy is what every project built on appgui measures its code against: the numbers in
  # clippy.toml, the three lints in [workspace.lints.clippy], and every package opting in. `-D
  # warnings` in `_clippy` turns a breach into a failure; this fails when the measuring itself has
  # been loosened or left out.
  bad=0
  complain() { echo "lint policy: $1" >&2; bad=1; }

  # clippy.toml: the three numbers, exactly.
  [ -f clippy.toml ] || complain "clippy.toml is missing"
  for setting in cognitive-complexity-threshold=15 too-many-lines-threshold=80 excessive-nesting-threshold=4; do
    name=${setting%=*}
    want=${setting#*=}
    got=$(sed -n "s/^$name *= *\\([0-9][0-9]*\\) *\$/\\1/p" clippy.toml 2>/dev/null | head -n 1)
    [ "$got" = "$want" ] || complain "clippy.toml must say $name = $want (it says ${got:-nothing})"
  done

  # The root manifest: each lint on, as a warning or a denial, never allowed.
  for lint in cognitive_complexity too_many_lines excessive_nesting; do
    level=$(awk -v lint="$lint" '
      /^\[/ { in_table = ($0 == "[workspace.lints.clippy]") ; next }
      in_table && $1 == lint { gsub(/"/, "", $3); print $3; exit }
    ' Cargo.toml)
    case "$level" in
      warn|deny|forbid) ;;
      *) complain "Cargo.toml: [workspace.lints.clippy] must set $lint to \"warn\" or \"deny\" (it says ${level:-nothing})" ;;
    esac
  done

  # Every package of the workspace takes them.
  # Two steps, so that a failing `cargo metadata` fails the recipe instead of checking nothing.
  metadata=$(cargo metadata --no-deps --format-version 1)
  manifests=$(printf '%s' "$metadata" | jq -r '.packages[].manifest_path')
  [ -n "$manifests" ] || complain "cargo metadata lists no package"
  for manifest in $manifests; do
    awk '
      /^\[/ { in_lints = ($0 == "[lints]"); next }
      in_lints && $1 == "workspace" && $3 == "true" { found = 1 }
      END { exit !found }
    ' "$manifest" || complain "$manifest: [lints] workspace = true is missing"
  done

  [ "$bad" = 0 ] || exit 1

# Formats the whole repository in place (dprint and rustfmt).
fmt:
  dprint fmt
  cargo fmt --all

# Known advisories in the dependencies, and their licences where there is a deny.toml. Needs network.
[script]
audit:
  #!/usr/bin/env sh
  for tool in cargo-audit cargo-deny; do
    [ "$tool" != cargo-deny ] || [ -f deny.toml ] || continue
    command -v "$tool" >/dev/null 2>&1 \
      || { echo "audit: $tool is not installed (the dev shell provides it)" >&2; exit 1; }
  done
  cargo audit
  if [ -f deny.toml ]; then
    cargo deny check licenses advisories
  fi

# Removes what was built.
clean:
  cargo clean
  # Beside the crates even when CARGO_TARGET_DIR puts the rest elsewhere.
  rm -rf target/web_bundle
