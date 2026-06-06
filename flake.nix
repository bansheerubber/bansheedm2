{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.05";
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
        pkgs = import nixpkgs { inherit system; };
        libraries = with pkgs; [
          libGL
          libX11
          libXcursor
          libXi
          libXrandr
          libxkbcommon
          stdenv.cc.cc.lib
          vulkan-loader
          wayland
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = libraries;
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath libraries;
          ICED_BACKEND = "wgpu";
        };

        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "bansheedm2";
          version = "0.1.0";

          buildInputs = libraries;

          postFixup =
            let
              libPath =
                with pkgs;
                lib.makeLibraryPath [
                  libGL
                  libX11
                  libXcursor
                  libXi
                  libXrandr
                  libxkbcommon
                  stdenv.cc.cc.lib
                  vulkan-loader
                  wayland
                ];
            in
            ''
              patchelf --set-rpath "${libPath}" "$out/bin/bansheedm2"
            '';

          src = pkgs.symlinkJoin {
            name = "source-with-assets";
            paths = [
              ./.
              ./fonts
            ];
          };

          cargoLock.lockFile = ./Cargo.lock;
        };
      }
    );
}
