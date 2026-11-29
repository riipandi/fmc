{
  description = "Terminal file viewer and manager with Markdown, code, image, and git diff views";

  # The release archives are the package: each system fetches its archive and checks the hash. packaging/nix/update.sh
  # writes the version and the four hashes at each release.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      version = "0.13.0";
      archives = {
        aarch64-darwin = {
          triple = "aarch64-apple-darwin";
          sha256 = "aafad5742b3a3bb91ca9d9413eba94e914753ba814ad6523334b1426e41c209d";
        };
        x86_64-darwin = {
          triple = "x86_64-apple-darwin";
          sha256 = "b588c5b9d8510803146bc50ebcfb49d041c812356a581341d50f2dad3bbbc7ec";
        };
        x86_64-linux = {
          triple = "x86_64-unknown-linux-gnu";
          sha256 = "47f6b78d90d5decd47ca954b45c0dafde270429de6ea456971d2cf28dabbe01d";
        };
        aarch64-linux = {
          triple = "aarch64-unknown-linux-gnu";
          sha256 = "89b34f186ab844e89652b3d61e62a793686fed113b03e5f3f54c97634d72b226";
        };
      };
      forSystems = f: lib.genAttrs (builtins.attrNames archives) (system: f system nixpkgs.legacyPackages.${system});
    in
    {
      packages = forSystems (
        system: pkgs:
        let
          archive = archives.${system};
          release = "fmc-${version}-${archive.triple}";
        in
        {
          default = pkgs.stdenv.mkDerivation {
            pname = "fmc";
            inherit version;
            src = pkgs.fetchurl {
              url = "https://github.com/riipandi/fmc/releases/download/v${version}/${release}.tar.gz";
              sha256 = archive.sha256;
            };
            # The Linux binary's only dynamic dependencies are glibc's (libc, libm, libdl, libpthread), so autoPatchelf
            # needs no buildInputs: it points the binary at the Nix glibc.
            nativeBuildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
            # The clipboard dlopens these on the first copy, so they are not DT_NEEDED: autoPatchelf adds their lib
            # directories to the RUNPATH, which is where dlopen searches.
            runtimeDependencies = lib.optionals pkgs.stdenv.hostPlatform.isLinux [
              pkgs.libxcb
              pkgs.wayland
            ];
            dontConfigure = true;
            dontBuild = true;
            installPhase = ''
              runHook preInstall
              install -Dm755 fmc $out/bin/fmc
              install -dm755 $out/share/doc/fmc $out/share/licenses/fmc
              install -m644 -t $out/share/licenses/fmc LICENSE-MIT LICENSE-APACHE
              install -m644 -t $out/share/doc/fmc README.md CHANGELOG.md THIRD_PARTY_LICENSES.html
              runHook postInstall
            '';
            # Runs `fmc --version` in the install check, so a binary the loader cannot start fails the build.
            doInstallCheck = true;
            nativeInstallCheckInputs = [ pkgs.versionCheckHook ];
            meta = {
              description = "Terminal file viewer and manager with Markdown, code, image, and git diff views";
              homepage = "https://github.com/riipandi/fmc";
              changelog = "https://github.com/riipandi/fmc/releases/tag/v${version}";
              license = with lib.licenses; OR [ mit asl20 ];
              mainProgram = "fmc";
              maintainers = [ ];
              platforms = builtins.attrNames archives;
              sourceProvenance = with lib.sourceTypes; [ binaryNativeCode ];
            };
          };
        }
      );

      apps = forSystems (
        system: _pkgs: {
          default = {
            type = "app";
            program = lib.getExe self.packages.${system}.default;
          };
        }
      );

      formatter = forSystems (_system: pkgs: pkgs.nixfmt);
    };
}
