{
  inputs = {
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nixpkgs.url = "nixpkgs/nixos-unstable";
    nixpkgs-stable.url = "github:NixOS/nixpkgs/nixos-25.05";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      fenix,
      nixpkgs,
      nixpkgs-stable,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ fenix.overlays.default ];
        };
        pkgs-stable = import nixpkgs-stable {
          inherit system;
        };
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [
            (pkgs.fenix.complete.withComponents [
              "cargo"
              "clippy"
              "rustfmt"
            ])
            (pkgs.fenix.stable.withComponents [
              "rust-src"
              "rustc"
            ])
            pkgs.rust-analyzer-nightly
            pkgs-stable.solana-cli
            pkgs-stable.anchor
          ];
        };
      }
    );
}
