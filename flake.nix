{
  description = "Terminal file viewer and manager with Markdown, code, image, and git diff views";

  # The release archives are the package: each system fetches its archive and checks the hash. packaging/nix/update.sh
  # writes the version and the four hashes at each release.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      version = "0.19.1";
      archives = {
        aarch64-darwin = {
          triple = "aarch64-apple-darwin";
          sha256 = "0ffaf05c2e057b3196e132e869df7ad4ec7ace3597f27c5b7b14bf4d93e57268";
        };
        x86_64-darwin = {
          triple = "x86_64-apple-darwin";
          sha256 = "ddd822e72b7973f3472e7d870296122ea943e6452f7568f9e65546d9129b2b4c";
        };
        x86_64-linux = {
          triple = "x86_64-unknown-linux-gnu";
          sha256 = "ccfb0b13fc657ec9ebc0aa1a6493607fc9d958ce3a4d1a8301c681210346788f";
        };
        aarch64-linux = {
          triple = "aarch64-unknown-linux-gnu";
          sha256 = "15781f14cd285feeaa8a1c0999c4d8845b3f09b2a6a842476d4cb711146f6b25";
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
