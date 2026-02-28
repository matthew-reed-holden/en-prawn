{
  description = "Crabmate - a chess engine in Rust";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    advisory-db = {
      url = "github:rustsec/advisory-db";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      flake-utils,
      rust-overlay,
      advisory-db,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        inherit (pkgs) lib;

        # Rust toolchain - stable with dev extensions
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
        };

        # Crane lib configured with our toolchain
        craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;
        src = craneLib.cleanCargoSource ./.;

        # Common build arguments shared across derivations
        commonArgs = {
          inherit src;
          strictDeps = true;

          buildInputs =
            lib.optionals pkgs.stdenv.isDarwin [
              pkgs.libiconv
              pkgs.darwin.cctools
            ]
            ++ lib.optionals pkgs.stdenv.isLinux [
              pkgs.stdenv.cc.cc.lib
            ];
        };

        # Build only dependencies (cached separately for fast rebuilds)
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;

        # Build the crabmate binary
        crabmate = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
          }
        );

        # Shared dev shell configuration
        mkDevShell =
          {
            toolchain,
            name ? "stable",
          }:
          let
            devCraneLib = (crane.mkLib pkgs).overrideToolchain toolchain;
          in
          devCraneLib.devShell {
            checks = self.checks.${system};

            packages = with pkgs; [
              # Cargo extensions
              cargo-watch
              cargo-edit
              cargo-nextest
              cargo-flamegraph
              cargo-audit

              # Nix tooling
              nixfmt
            ];

            shellHook = ''
              echo "crabmate dev [${name}] | $(rustc --version)"
            '';
          };

      in
      {
        checks = {
          # Build the crate as part of `nix flake check`
          inherit crabmate;

          # Clippy lints (deny warnings)
          crabmate-clippy = craneLib.cargoClippy (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            }
          );

          # Rustdoc warnings
          crabmate-doc = craneLib.cargoDoc (
            commonArgs
            // {
              inherit cargoArtifacts;
              env.RUSTDOCFLAGS = "--deny warnings";
            }
          );

          # Formatting check
          crabmate-fmt = craneLib.cargoFmt {
            inherit src;
          };

          # Run tests via nextest
          crabmate-nextest = craneLib.cargoNextest (
            commonArgs
            // {
              inherit cargoArtifacts;
              partitions = 1;
              partitionType = "count";
              cargoNextestPartitionsExtraArgs = "--no-tests=pass";
            }
          );

          # Audit dependencies for known vulnerabilities
          crabmate-audit = craneLib.cargoAudit {
            inherit src advisory-db;
          };
        };

        packages.default = crabmate;

        apps.default = flake-utils.lib.mkApp {
          drv = crabmate;
        };

        devShells = {
          default = mkDevShell {
            toolchain = rustToolchain;
            name = "stable";
          };

          nightly = mkDevShell {
            toolchain = pkgs.rust-bin.nightly.latest.default.override {
              extensions = [
                "rust-src"
                "rust-analyzer"
                "clippy"
                "rustfmt"
              ];
            };
            name = "nightly";
          };
        };
      }
    );
}
