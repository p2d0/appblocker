{ pkgs }:

with pkgs;

# Configure your development environment.
devshell.mkShell {
  name = "standing_bot";
  motd = ''
Entered standing_bot app development environment.
'';
  env = [
    {
      name = "PKG_CONFIG_PATH";
      value = "${openssl.dev}/lib/pkgconfig:${opencv4}/lib/pkgconfig:${ffmpeg.dev}/lib/pkgconfig:${gtk4.dev}/lib/pkgconfig:${gtk4-layer-shell}/lib/pkgconfig";
    }
    {
      name = "LIBCLANG_PATH";
      value = "${libclang.lib}/lib";
    }
    {
      name = "LD_LIBRARY_PATH";
      value = "${wayland}/lib:${libxkbcommon}/lib";
    }
  ];
  packages = [
    ffmpeg.dev
    libclang.lib
    wayland
    gtk4
    gtk4-layer-shell
    # opencv.cxxdev
    opencv4
    sqlite
    pkg-config
    openssl.dev
    libiconv
    rustc
    cargo
    rustfmt
    clippy
    rust-analyzer
    gdb
  ];
}
