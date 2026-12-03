{
  description = "Advent of Code Environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        devShells = rec {
          default = go;

          go = pkgs.mkShell {
            buildInputs = [
              pkgs.go
              pkgs.gopls
            ];

            shellHook = ''
              echo " go: $(go version)"
            '';
          };

          rust = pkgs.mkShell {
            buildInputs = [
              pkgs.rustc
              pkgs.cargo
              pkgs.rustfmt
              pkgs.rust-analyzer
              pkgs.clippy
            ];

            shellHook = ''
                  echo " cargo: $(cargo --version)"
                  echo " rustc: $(rustc --version)"
              echo " rustfmt: $(rustfmt --version)"
            '';
          };
        };
      }
    );
}
