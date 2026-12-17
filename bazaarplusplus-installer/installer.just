set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments

# Run the source-only gate, including Rust/JS tests and the frontend build.
check:
    bun run verify --source-only

# Run one source verification subset (frontend or native) for CI.
[arg('subset', pattern='frontend|native')]
check-subset subset:
    bun run verify --source-only --subset "$1"

# Pre-commit subset; full Rust checks, tests, binding generation and builds run in check.
check-fast:
    bun run format:check
    bun run lint
    bun run typecheck
    cargo fmt --all --manifest-path src-tauri/Cargo.toml -- --check
    bun run docs:check

# Check the exporter on its own, without Tauri or the installer's dependency features.
check-card-catalog:
    cd src-tauri && cargo fmt -p card-catalog -- --check
    cd src-tauri && cargo clippy --locked -p card-catalog --all-targets -- -D warnings

# Exercise the offline and publication exporter against the UI kit contract.
test-card-catalog:
    cd src-tauri && cargo test --locked -p card-catalog

# Compile the macOS Icon Composer asset with Xcode actool.
compile-macos-icon:
    bun scripts/release/compile-macos-icon.ts

# Generate bindings and run the Rust and JavaScript tests.
test:
    bun run test

# Run the macOS install and repair acceptance tests against a packaged resource directory and a copied game.
acceptance:
    [ "$(uname -s)" = Darwin ] || { echo "installer::acceptance runs on macOS only" >&2; exit 1; }
    : "${BPP_ACCEPTANCE_RESOURCE_DIR:?set it to a packaged macOS resource directory holding BepInExSource/BepInEx.zip and Trampoline/bpp_launcher}"
    : "${BPP_TEST_GAME_ROOT:?set it to a The Bazaar installation whose TheBazaar.app is copied; the source is never modified}"
    TAURI_CONFIG='{"bundle":{"resources":[]}}' cargo build --manifest-path src-tauri/Cargo.toml --bin bppinstaller
    BPP_TEST_INSTALLER_CLI="$(pwd)/src-tauri/target/debug/bppinstaller" TAURI_CONFIG='{"bundle":{"resources":[]}}' cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored fresh_install_writes_payload_and_signed_trampoline_without_quitting_steam copied_steam_bundle_repair_acceptance

# Extract Card Art from a `just release::card-art download` directory into <out>; options as card-catalog's usage line.
card-art game out *args:
    cargo run --quiet --locked --release --manifest-path src-tauri/Cargo.toml -p card-catalog --bin card-catalog -- "$1/Data" "$1/GameData.db.zip" "$2" "${@:3}"

# Run the headless installer from source; use --help for commands.
cli *args:
    bun scripts/headless.ts "$@"

# Start the frontend development server (not the desktop app).
dev:
    bun run dev

# Start the full Tauri desktop app; installs locked Bun dependencies before launch.
app:
    (cd .. && bun install --frozen-lockfile)
    bun run tauri dev

# Stage the verified upstream Windows Payload for Fedora development or packaging.
proton-prepare:
    bun scripts/proton-payload.ts

# Build the Fedora x86-64 RPM with the verified Windows Payload.
proton-rpm: proton-prepare
    bun run tauri build --bundles rpm -- --locked

# Build the Debian x86-64 package with the verified Windows Payload.
proton-deb: proton-prepare
    bun run tauri build --bundles deb -- --locked

# Build all Linux bundle formats (AppImage, Debian and RPM) with the verified
# Windows Payload. Covers native Steam, Flatpak Steam and Snap Steam installs.
proton-linux: proton-prepare
    bun run tauri build --bundles appimage,deb,rpm -- --locked

# Build the AppImage bundle (portable single-file installer).
proton-appimage: proton-prepare
    bun run tauri build --bundles appimage -- --locked

# Format installer sources in place.
fmt:
    bun run format
