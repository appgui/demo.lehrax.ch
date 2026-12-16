#!/usr/bin/env -S just --justfile
# The Android SDK, NDK and JDK: where they are, and what is missing. Imported by the framework's
# Justfile and by app.just.

# `nix develop` provides everything (flake.nix). Without it, the SDK, NDK and JDK are looked for
# where the other projects keep them; set ANDROID_HOME or ANDROID_JAVA_HOME to use others.
# Versions are pinned (rules/style.md).
android_target := "aarch64-linux-android"
android_ndk_version := "30.0.16248370"
android_jdk_version := "17"
android_platform := "35"
android_build_tools := "35.0.0"
android_home := env("ANDROID_HOME", env("HOME") + "/.android-sdk")
android_java_home := env("ANDROID_JAVA_HOME", env("HOME") + "/.android-jdk/jdk-" + android_jdk_version)

# Prints the environment the Android tools want, as shell lines to `eval`.
[script]
_android_exports:
  #!/usr/bin/env sh
  cat <<EOF2
  export ANDROID_HOME="{{android_home}}"
  export ANDROID_SDK_ROOT="{{android_home}}"
  export ANDROID_NDK_HOME="{{android_home}}/ndk/{{android_ndk_version}}"
  export ANDROID_NDK_ROOT="{{android_home}}/ndk/{{android_ndk_version}}"
  export ANDROID_JAR="{{android_home}}/platforms/android-{{android_platform}}/android.jar"
  export ANDROID_PLATFORM="{{android_platform}}"
  export ANDROID_BUILD_TOOLS_VERSION="{{android_build_tools}}"
  export JAVA_HOME="{{android_java_home}}"
  export PATH="{{android_java_home}}/bin:\$PATH"
  EOF2

# Says what is missing for an Android build, and nothing if all is there. Installs nothing.
[script]
_android_setup_check:
  #!/usr/bin/env sh
  missing=0
  need() {
    if [ ! -e "$1" ]; then
      echo "MISSING  $1  ($2)"
      missing=1
    fi
  }
  need "{{android_home}}/ndk/{{android_ndk_version}}" "sdkmanager 'ndk;{{android_ndk_version}}'"
  need "{{android_home}}/platforms/android-{{android_platform}}/android.jar" "sdkmanager 'platforms;android-{{android_platform}}'"
  need "{{android_home}}/build-tools/{{android_build_tools}}" "sdkmanager 'build-tools;{{android_build_tools}}'"
  need "{{android_java_home}}/bin/javac" "a JDK {{android_jdk_version}}; set ANDROID_JAVA_HOME to use another"
  if [ ! -d "$(rustc --print target-libdir --target {{android_target}} 2>/dev/null)" ]; then
    echo "MISSING  the Rust target {{android_target}}  (rust-toolchain.toml, nix develop)"
    missing=1
  fi
  if ! command -v cargo-apk2 >/dev/null 2>&1; then
    echo "MISSING  cargo-apk2  (nix develop)"
    missing=1
  fi
  if [ "$missing" != 0 ]; then
    echo "All of these come with the dev shell: nix develop"
    exit 1
  fi
