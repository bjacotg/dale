{
  description = "Dale development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        topcoat-cli = pkgs.rustPlatform.buildRustPackage rec {
          pname = "topcoat-cli";
          version = "0.5.0";

          src = pkgs.fetchCrate {
            inherit pname version;
            hash = "sha256-Z/Z9KCIj6M36MvKOpC3b0S24MPpov2nQCdNCg1Fp98U=";
          };
          cargoHash = "sha256-9KeF31rlUp5EuirfvIN7Cs0KUuZFvirYyQWFB4Ud5CE=";
          doCheck = false;
        };
        cargo-topcoat-fmt = pkgs.writeShellApplication {
          name = "cargo-topcoat-fmt";

          runtimeInputs = with pkgs; [
            cargo
            rustfmt
            topcoat-cli
            coreutils
          ];

          text = ''
            #!/usr/bin/env bash
            set -eo pipefail

            topcoat fmt --stdin 2>/dev/null | rustfmt --edition=2024 2>/dev/null
          '';
        };
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            rustc
            cargo
            clippy
            topcoat-cli
            rust-analyzer
            cargo-topcoat-fmt
            rustfmt
          ];

          buildInputs = [
          ];
        };
      }
    );
}
