#!/usr/bin/env -S just --justfile
# Compatibility scripts to allow running

[unix]
set shell := ["sh", "-eu", "-c"]
[windows]
set shell := ["C:/Program Files/Git/bin/sh.exe", "-c"]

# [unix]
# shebang := "/usr/bin/env sh"
# [windows]
# shebang := 'C:\PROGRA~1\Git\usr\bin\sh.exe'

[unix]
set script-interpreter := ["sh", "-eu"]
[windows]
set script-interpreter := ["C:/Program Files/Git/usr/bin/sh.exe", "-eu"]

[unix]
just_executable := "just"
[windows]
just_executable := "just.exe"

# [unix]
# _:
#   @{{just_executable()}} --justfile '{{justfile()}}' --list
# [windows]
# [script("C:/Program Files/Git/bin/sh.exe")]
# _:
#   just.exe --justfile '{{justfile()}}' --list

[script]
_inside_dev_shell_:
  #!/usr/bin/env sh
  if [ -n "${IN_NIX_SHELL:-}" ]; then
    echo '[INFO] nix develop'
  else
    echo '[ERROR] Only allowed in "nix develop" shell'
    exit 1
  fi

[unix]
sh:
  nix develop

[windows]
[script("C:/Program Files/Git/bin/sh.exe")]
sh:
  wsl -e sh -c 'nix develop --extra-experimental-features "nix-command flakes"'

# ----------------------------

z_test_note_1:
  echo 'scripts without extra whitespace'
  echo 'are easily interpreted directly'

[script]
z_test_note_2:
  #!/usr/bin/env sh
  if true; then
    echo 'Scripts starting with #!some_shebang'
    echo 'must have [script] decorator before.'
    echo 'Otherwise, Windows cygpath eval fails.'
  fi

z_test_note_3: _inside_dev_shell_
  echo '[INFO] only allowed in nix develop shell'
