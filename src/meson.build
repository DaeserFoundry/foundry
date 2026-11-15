# check for cargo stuff
cargo = find_program('cargo')
cargo_options = ['--manifest-path', meson.project_source_root() / 'Cargo.toml']
cargo_options += ['--target-dir', meson.project_build_root() / 'target']

# profiles
if not is_devbuild
  cargo_options += ['--release']
  rust_target = 'release'
else
  rust_target = 'debug'
endif

# build target
custom_target(
  'cargo-build',
  build_by_default: true,
  build_always_stale: true,
  depends: resources,
  output: meson.project_name(),
  console: true,
  install: true,
  install_dir: bindir,
  env: {
    'CARGO_HOME': meson.project_build_root() / 'cargo-home',
    'RESOURCES_FILE': pkgdatadir / 'foundry.gresource',
    'APP_ID': application_id,
    'RUST_LOG': 'info',
  },
  command: [
    cargo,
    'build',
    cargo_options,
    '&&',
    'cp',
    meson.project_build_root() / 'target' / rust_target / meson.project_name(),
    '@OUTPUT@',
  ],
)
