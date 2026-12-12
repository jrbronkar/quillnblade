{
  description = "Quill & Blade — Dark-fantasy shifting-perspective cooperative roguelike in Bevy (Rust)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
        };

        linuxLibs = with pkgs; [
          udev
          alsa-lib
          vulkan-loader
          libxkbcommon
          wayland
          xorg.libX11
          xorg.libXcursor
          xorg.libXi
          xorg.libXrandr
        ];

        darwinLibs = with pkgs; [
          libiconv
        ];

        runtimeLibs =
          pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux linuxLibs
          ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isDarwin darwinLibs;
      in
      {
        # Keep the art toolchain optional for gameplay and CI builds.
        packages.blender = pkgs.blender;
        apps.blender = {
          type = "app";
          program = "${pkgs.blender}/bin/blender";
        };

        devShells.default = pkgs.mkShell {
          name = "quillnblade-dev";

          nativeBuildInputs = with pkgs; [
            rustToolchain
            pkg-config
          ];

          buildInputs = runtimeLibs;

          RUST_BACKTRACE = "1";
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";

          LD_LIBRARY_PATH = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux
            (pkgs.lib.makeLibraryPath linuxLibs);

          shellHook = ''
            echo "Quill & Blade Nix devShell ready ($(rustc --version))"
            echo "  cargo run   — launch the shifting-perspective valley sandbox"
            echo "  cargo test  — run workspace tests"
          '';
        };
      }
    );
}
