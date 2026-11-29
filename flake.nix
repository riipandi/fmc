{
  description = "A terminal file browser with Markdown, code, image, and git diff views";

  # The release archives are the package: each system fetches its archive and checks the hash. packaging/nix/update.sh
  # writes the version and the four hashes at each release.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      version = "0.11.0";
      archives = {
        aarch64-darwin = {
          triple = "aarch64-apple-darwin";
          sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        };
        x86_64-darwin = {
          triple = "x86_64-apple-darwin";
          sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        };
        x86_64-linux = {
          triple = "x86_64-unknown-linux-gnu";
          sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        };
        aarch64-linux = {
          triple = "aarch64-unknown-linux-gnu";
          sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        };
      };
      forSystems = f: nixpkgs.lib.genAttrs (builtins.attrNames archives) (system: f system nixpkgs.legacyPackages.${system});
    in
    {
      packages = forSystems (
        system: pkgs:
        let
          archive = archives.${system};
        in
        {
          default = pkgs.stdenv.mkDerivation {
            pname = "fmc";
            inherit version;
            src = pkgs.fetchurl {
              url = "https://github.com/riipandi/fmc/releases/download/v${version}/fmc-${version}-${archive.triple}.tar.gz";
              sha256 = archive.sha256;
            };
            # The Linux binary links glibc 2.17 through zig; autoPatchelf points it at the Nix glibc.
            nativeBuildInputs = pkgs.lib.optionals pkgs.stdenv.isLinux [ pkgs.autoPatchelfHook ];
            installPhase = ''
              runHook preInstall
              install -Dm755 fmc $out/bin/fmc
              runHook postInstall
            '';
            meta = {
              description = "A terminal file browser with Markdown, code, image, and git diff views";
              homepage = "https://github.com/riipandi/fmc";
              license = with pkgs.lib.licenses; [
                mit
                asl20
              ];
              mainProgram = "fmc";
              platforms = builtins.attrNames archives;
            };
          };
        }
      );

      apps = forSystems (
        system: _pkgs: {
          default = {
            type = "app";
            program = "${self.packages.${system}.default}/bin/fmc";
          };
        }
      );
    };
}
