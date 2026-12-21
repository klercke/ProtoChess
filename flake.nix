{
  description = "ProtoChess, a chess game and engine";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    git-hooks-nix = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      imports = [ inputs.git-hooks-nix.flakeModule ];

      systems = [
        "x86_64-linux"
      ];

      perSystem =
        {
          config,
          system,
          pkgs,
          lib,
          ...
        }:
        let
          toolchainFor = p: p.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          craneLib = (inputs.crane.mkLib pkgs).overrideToolchain toolchainFor;

          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              (craneLib.fileset.commonCargoSources ./.)
            ];
          };

          commonArgs = {
            inherit src;
            strictDeps = true;
          };

          cargoArtifacts = craneLib.buildDepsOnly commonArgs;

          protochess = craneLib.buildPackage (
            commonArgs
            // {
              inherit cargoArtifacts;
              doCheck = false;
            }
          );

          pkgsMusl = pkgs.pkgsCross.musl64;
          craneLibMusl = (inputs.crane.mkLib pkgsMusl).overrideToolchain toolchainFor;
          protochess-static = pkgsMusl.callPackage (
            _:
            craneLibMusl.buildPackage {
              inherit src;
              strictDeps = true;
              doCheck = false;
            }
          ) { };

          image = pkgs.dockerTools.buildLayeredImage {
            name = "ghcr.io/klercke/protochess";
            tag = protochess-static.version;
            config = {
              Entrypoint = [ "${protochess-static}/bin/protochess" ];
              User = "65534:65534";
              Labels = {
                "org.opencontainers.image.source" = "https://github.com/klercke/ProtoChess";
                "org.opencontainers.image.licenses" = "AGPL-3.0-or-later";
              };
            };
          };

          staticOnly = lib.optionalAttrs (system == "x86_64-linux") { inherit protochess-static image; };
        in
        {
          _module.args.pkgs = import inputs.nixpkgs {
            inherit system;
            overlays = [ inputs.rust-overlay.overlays.default ];
          };

          packages = {
            default = protochess;
            inherit protochess;
          }
          // staticOnly;

          checks = {
            inherit protochess;

            clippy = craneLib.cargoClippy (
              commonArgs
              // {
                inherit cargoArtifacts;
                cargoClippyExtraArgs = "--all-targets -- --deny warnings";
              }
            );

            nextest = craneLib.cargoNextest (
              commonArgs
              // {
                inherit cargoArtifacts;
                cargoNextestExtraArgs = "--run-ignored all";
              }
            );

            deny = craneLib.cargoDeny (
              commonArgs
              // {
                src = lib.fileset.toSource {
                  root = ./.;
                  fileset = lib.fileset.unions [
                    (craneLib.fileset.commonCargoSources ./.)
                    ./deny.toml
                  ];
                };
              }
            );
          }
          // staticOnly;

          pre-commit.settings = {
            package = pkgs.prek;
            hooks = {
              rustfmt = {
                enable = true;
                packageOverrides = {
                  cargo = toolchainFor pkgs;
                  rustfmt = toolchainFor pkgs;
                };
              };
              nixfmt.enable = true;
              statix.enable = true;
              deadnix.enable = true;
              taplo.enable = true;
              typos = {
                enable = true;
                excludes = [ "^CHANGELOG\\.md$" ];
              };
              actionlint.enable = true;
              zizmor.enable = true;
              convco.enable = true;
              reuse.enable = true;
            };
          };

          devShells.default = craneLib.devShell {
            packages = [
              pkgs.cargo-deny
              pkgs.cargo-llvm-cov
              pkgs.cargo-nextest
              pkgs.prek
            ]
            ++ config.pre-commit.settings.enabledPackages;
            shellHook = config.pre-commit.installationScript;
          };

          formatter = pkgs.nixfmt;
        };
    };
}
