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
        latestNightly = pkgs.rust-bin.selectLatestNightlyWith (
          toolchain:
          toolchain.default.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
          }
        );

        nightlyRustPlatform = pkgs.makeRustPlatform {
          cargo = latestNightly;
          rustc = latestNightly;
        };

        topcoat-cli = nightlyRustPlatform.buildRustPackage rec {
          pname = "topcoat-cli";
          version = "0.11.0";

          src = pkgs.fetchCrate {
            inherit pname version;
            hash = "sha256-x9hEjO3Zx+o/onCwmIAD6uVJ+DJHaJV9KUBnDNFlS5U=";
          };
          cargoHash = "sha256-udepDW8t6mM2CSPdCFVdffY7n8ZsgiHtOAZMOUTEhz0=";
          doCheck = false;
        };
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = [
            latestNightly
            topcoat-cli
            pkgs.tailwindcss_4
          ];

          shellHook = ''
            export TAILWIND_PATH="${pkgs.tailwindcss_4}/bin/tailwindcss"
          '';

          buildInputs = [
          ];
        };
      }
    );
}
