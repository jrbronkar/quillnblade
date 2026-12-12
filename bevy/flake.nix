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
          targets = [ "wasm32-unknown-unknown" ];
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
            python3
            wasm-bindgen-cli_0_2_129
          ];

          buildInputs = runtimeLibs;

          RUST_BACKTRACE = "1";
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";

          LD_LIBRARY_PATH = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux
            (pkgs.lib.makeLibraryPath linuxLibs);

          shellHook = ''
            echo "Quill & Blade Nix devShell ready ($(rustc --version), $(wasm-bindgen --version))"
            echo "  cargo run                        — build and launch the browser game"
            echo "  cargo run -p quillnblade-client  — launch the native desktop client"
            echo "  cargo test --workspace           — run workspace tests"
          '';
        };
      }
    );
}
