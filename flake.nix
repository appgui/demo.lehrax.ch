{
  description = "demo";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        # Wayland/X11-style graphics libs only exist on Linux
        linuxGraphicsLibs = with pkgs; [
          wayland
          libxkbcommon
          libGL
        ];

        # Uses rust-toolchain.toml if present, otherwise a recent stable
        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        # Fallback if the file is missing:
        # rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        #   extensions = [ "rust-src" "rust-analyzer" ];
        #   targets = [ "wasm32-unknown-unknown" ];
        # };

        # Google ships no NDK for ARM Linux, so nixpkgs has none to give. There the SDK is the x86_64
        # one from Google, kept in ~/.android-sdk (Just_parts) and run under an x86_64 emulator (FEX).
        hasAndroidSdk = system != "aarch64-linux";

        # Android: the host needs nothing but Nix. A package set of its own, so that the unfree SDK and
        # its licence (https://developer.android.com/studio/terms) stay out of the other outputs.
        androidPkgs = import nixpkgs {
          inherit system;
          config = {
            allowUnfree = true;
            android_sdk.accept_license = true;
          };
        };

        # Versions as in the framework's Just_parts/android_sdk.just; the platform is the target_sdk_version of controller/android.
        androidSdk =
          (androidPkgs.androidenv.composeAndroidPackages {
            platformVersions = [ "35" ];
            buildToolsVersions = [ "35.0.0" ];
            includeNDK = true;
            ndkVersions = [ "30.0.16248370" ];
            includeEmulator = false;
          }).androidsdk;

        # Not in nixpkgs.
        cargoApk2 =
          let
            rustPlatform = pkgs.makeRustPlatform {
              cargo = rustToolchain;
              rustc = rustToolchain;
            };
          in
          rustPlatform.buildRustPackage rec {
            pname = "cargo-apk2";
            version = "1.5.0";
            src = pkgs.fetchCrate {
              inherit pname version;
              hash = "sha256-dQXYVdFBALZjZkgA7U2+tR60PDYEAUIcSDVIzF/2dhY=";
            };
            cargoHash = "sha256-N3rPNcfzyiAeH+5H2Uv3FNsSwEPx56GcXJf8wguHkog=";
            doCheck = false;
          };

        # Windows is built from here, for the GNU target: nothing is installed on Windows for it. The C
        # compiler of that target, and the thread library its standard library links to.
        mingw = pkgs.pkgsCross.mingw-msvcrt-x86_64;

      in
      {
        devShells.default = pkgs.mkShell {
          name = "demo";

          buildInputs =
            with pkgs;
            [
              # Rust
              rustToolchain
              rust-analyzer

              # Tools
              just # CI runs every job as `nix develop --command just <recipe>`
              git # `just secrets` asks it which files are tracked
              gitleaks # `just secrets` scans with it
              cargo-audit # `just audit` reads the advisories with it
              jq # the recipes read names from `cargo metadata`
              fzf # `just run` and friends offer the capabilities to mark
              # Builds the browser bundle. Must match wasm-bindgen in Cargo.lock; if it does not,
              # `just build` installs a matching one into .tools instead.
              wasm-bindgen-cli
              dprint
              pkg-config
              openssl

              # Graphics / Slint
              fontconfig
              freetype

              # AppImage (appimagetool is not in this nixpkgs; `just release appimage` expects it on PATH)
              desktop-file-utils

              # Misc
              imagemagick
              ninja
              unzip

              # Android
              androidPkgs.jdk17
              cargoApk2

              # Windows (x86_64-pc-windows-gnu): `x86_64-w64-mingw32-gcc` and its `windres`
              mingw.stdenv.cc
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux linuxGraphicsLibs
            ++ pkgs.lib.optionals hasAndroidSdk [
              androidSdk # also brings adb
            ];
          # macOS frameworks (CoreServices etc.) come with the default stdenv SDK;
          # the old darwin.apple_sdk.frameworks.* stubs were removed from nixpkgs.

          # These replace whatever the host has set.
          env = {
            ANDROID_JAVA_HOME = androidPkgs.jdk17.home;
            JAVA_HOME = androidPkgs.jdk17.home;

            # Cargo and the `cc` crate use the cross compiler for the Windows target only.
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "x86_64-w64-mingw32-gcc";
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
            CC_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-gcc";
            AR_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-ar";
          }
          // pkgs.lib.optionalAttrs hasAndroidSdk {
            ANDROID_HOME = "${androidSdk}/libexec/android-sdk";
          };

          shellHook = ''
            mkdir -m 0755 -p /run/user/$(id -u)/just 2>/dev/null || true

            export LD_LIBRARY_PATH=${
              pkgs.lib.makeLibraryPath (
                [
                  pkgs.openssl
                  pkgs.fontconfig
                  pkgs.freetype
                ]
                ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux linuxGraphicsLibs
              )
            }:$LD_LIBRARY_PATH

            export PKG_CONFIG_PATH="${pkgs.openssl.dev}/lib/pkgconfig:${pkgs.fontconfig.dev}/lib/pkgconfig:${pkgs.freetype.dev}/lib/pkgconfig:$PKG_CONFIG_PATH"

            export OPENSSL_DIR="${pkgs.openssl.dev}"
            export OPENSSL_LIB_DIR="${pkgs.openssl.out}/lib"
            export OPENSSL_INCLUDE_DIR="${pkgs.openssl.dev}/include"

            if command -v just.exe >/dev/null 2>&1; then
              alias just=just.exe
              export IS_WSL_ENV='1'
            fi

            export PS1='\[\e[94;40m\]\w \$ \[\e[0m\]'
          '';
        };

      }
    );
}
