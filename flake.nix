{
  description = "Terminal file viewer and manager with Markdown, code, image, and git diff views";

  # The release archives are the package: each system fetches its archive and checks the hash. packaging/nix/update.sh
  # writes the version and the four hashes at each release.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      version = "0.12.0";
      archives = {
        aarch64-darwin = {
          triple = "aarch64-apple-darwin";
          sha256 = "7568bd7409d33d4638340e38d765960829adcc94b246c7f31500aa4e7f782fc3";
        };
        x86_64-darwin = {
          triple = "x86_64-apple-darwin";
          sha256 = "9e0ac58b2a440ce2d5f6c2ebb9ee2525d8487bacd9cd6ee4b6fc978b327e18b6";
        };
        x86_64-linux = {
          triple = "x86_64-unknown-linux-gnu";
          sha256 = "ecf58300d896b566e642a8fa67dafca13eaeac1aae3b85ad52c5aeb0cbb31d13";
        };
        aarch64-linux = {
          triple = "aarch64-unknown-linux-gnu";
          sha256 = "cfa576b18937239794ebb53782e6abebd2907ad3fdf5c04b8fa5b1fceece1741";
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
              description = "Terminal file viewer and manager with Markdown, code, image, and git diff views";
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
