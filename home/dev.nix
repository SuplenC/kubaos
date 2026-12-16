# Developer tools for everyone, and the user's own in ~/.local/bin on PATH.
# Rust's toolchain and cargo tools are the Rust Suite's (suites/rust.nix).
{ pkgs, ... }:
{
  home.packages = [
    pkgs.hyperfine
    # protoc, which build scripts that generate code from .proto files run.
    pkgs.protobuf
  ];

  home.sessionPath = [ "$HOME/.local/bin" ];
}
