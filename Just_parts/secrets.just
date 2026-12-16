#!/usr/bin/env -S just --justfile
# The secret check of the framework and of every application built on it. `lint` runs it.

# Fails if git holds a secret or could: missing ignore rules, secret files, secrets inside files.
[script]
secrets:
  #!/usr/bin/env sh
  die() {
    printf 'secrets: %s\n' "$*" >&2
    exit 1
  }

  for tool in git gitleaks tar; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is not installed (the dev shell provides it)"
  done

  top=$(git rev-parse --show-toplevel)
  cd "$top"

  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT

  # Ignore files of this machine must not count: a clone elsewhere does not have them.
  repo_git() {
    git -c core.excludesFile=/dev/null "$@"
  }

  # grep that treats "nothing found" as success and anything worse as failure.
  filter() {
    status=0
    grep "$@" || status=$?
    [ "$status" -le 1 ] || die "grep failed"
  }

  failed=0

  # 1. The repository's own .gitignore files must ignore the usual secrets, wherever they are put.
  missing=''
  for probe in .env .env.local probe.env probe/probe.env probe.keystore probe/probe.jks probe.p12 \
    probe.pfx probe.pem probe.key .cargo/credentials.toml; do
    status=0
    match=$(repo_git check-ignore -v --no-index -- "$probe") || status=$?
    [ "$status" -le 1 ] || die "git check-ignore failed"
    case $match in
    *.gitignore:*:!*) missing="$missing $probe" ;;
    *.gitignore:*) ;;
    *) missing="$missing $probe" ;;
    esac
  done
  if [ -n "$missing" ]; then
    printf 'secrets: .gitignore does not ignore:%s\n' "$missing" >&2
    printf 'secrets: restore the rules (.env, .env.*, *.env, *.keystore, *.jks, *.p12, *.pfx, *.pem,\n' >&2
    printf '         *.key, **/.cargo/credentials*)\n' >&2
    failed=1
  fi

  # 2. No file named like a secret: tracked, untracked but not ignored, or anywhere in the history.
  repo_git ls-files -z --cached --others --exclude-standard >"$tmp/files.z"
  repo_git log --all --no-renames --format= --name-only -z >"$tmp/history.z"
  tr '\0' '\n' <"$tmp/files.z" >"$tmp/files"
  tr '\0' '\n' <"$tmp/history.z" >"$tmp/history"

  secret='(^|/)(\.env(\.[^/]*)?|[^/]*\.env|[^/]*\.(keystore|jks|p12|pfx|pem|key|ppk)|id_(rsa|dsa|ecdsa|ed25519)[^/]*|\.netrc|\.git-credentials|credentials(\.(json|toml|ya?ml))?|client_secret[^/]*\.json|service[-_]account[^/]*\.json|secrets?\.(json|toml|ya?ml|properties|txt))$'
  harmless='\.(example|sample|template|pub)$'

  for list in files history; do
    filter -iE "$secret" "$tmp/$list" >"$tmp/named"
    filter -viE "$harmless" "$tmp/named" >"$tmp/found"
    [ -s "$tmp/found" ] || continue
    if [ "$list" = files ]; then
      printf 'secrets: files that are tracked, or one `git add` away from it:\n' >&2
    else
      printf 'secrets: files that are in the history (change the secret first, then rewrite it):\n' >&2
    fi
    sort -u "$tmp/found" | sed 's/^/  /' >&2
    failed=1
  done

  # 3. No secret inside a file: what could be committed, what is staged, and the history.
  mkdir "$tmp/tree"
  while IFS= read -r file; do
    if [ -f "$file" ] && [ ! -L "$file" ]; then
      printf '%s\n' "$file"
    fi
  done <"$tmp/files" >"$tmp/present"
  tr '\n' '\0' <"$tmp/present" >"$tmp/present.z"
  tar --null -T "$tmp/present.z" -cf "$tmp/tree.tar"
  tar -xf "$tmp/tree.tar" -C "$tmp/tree"

  scan() {
    gitleaks "$@" --redact --no-banner --log-level warn --verbose >&2 || failed=1
  }
  (cd "$tmp/tree" && gitleaks dir . --redact --no-banner --log-level warn --verbose >&2) || failed=1
  scan git --staged .
  scan git .

  [ "$failed" = 0 ] || die "FAILED. Do not stage, commit or push until this passes."
  echo "secrets: none found."
