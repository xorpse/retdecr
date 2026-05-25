{
  description = "retdecr — Rust bindings to the retdec decompiler";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

        rustToolchain =
          pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

        commonBuildInputs = with pkgs; [
          openssl
          zlib
        ];

        darwinBuildInputs = with pkgs;
          lib.optionals stdenv.isDarwin [ libiconv ];

        commonNativeBuildInputs = with pkgs; [
          rustToolchain
          cmake
          ninja
          pkg-config
          python3
          perl
          git
          autoconf
          automake
          libtool
          flex
          bison
          zig
        ];
      in {
        devShells.default = pkgs.mkShell {
          buildInputs = commonBuildInputs ++ darwinBuildInputs;
          nativeBuildInputs = commonNativeBuildInputs;

          OPENSSL_DIR = "${pkgs.openssl.dev}";
          OPENSSL_LIB_DIR = "${pkgs.openssl.out}/lib";
          OPENSSL_INCLUDE_DIR = "${pkgs.openssl.dev}/include";

          shellHook = ''
            unset CPATH C_INCLUDE_PATH CPLUS_INCLUDE_PATH OBJC_INCLUDE_PATH
            unset LIBRARY_PATH DYLD_LIBRARY_PATH DYLD_FALLBACK_LIBRARY_PATH
            export PKG_CONFIG_PATH="${pkgs.openssl.dev}/lib/pkgconfig"
          '';
        };
      });
}
