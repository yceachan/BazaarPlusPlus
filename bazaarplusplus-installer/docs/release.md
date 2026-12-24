# Release

Product versioning, isolated Payload preparation, immutable uploads and complete-release promotion are owned by the [workspace release flow](../../docs/release.md). The installer owns platform packaging and official signing.

## Verification Gates

- `bun run verify --source-only` is the clean-checkout source gate. `bun run verify --release-platform <macos|windows>` adds real Payload validation for one platform.
- `tauriSourceEnvironment` in `scripts/tauri-source-env.ts` clears Tauri bundle resources in child processes for source verification and binding export, so Clippy and Rust tests do not require a prepared release ZIP. Release verification's Clippy and Payload checks keep the original resource configuration.
- `verificationSteps` in `scripts/checks/verify.ts` owns one ordered list for complete verification and the source subsets. The frontend subset checks formatting, lint, TypeScript, frontend and script tests, documentation, source projections and the production frontend build using committed bindings. The native subset checks Rust formatting, the locked Cargo graph, Clippy, real binding generation with Rust tests, generated drift and source projections; Windows also runs the script tests. Only release verification builds strict rustdoc. Shared steps run only once in the complete gate.
- Pass `--source-only --subset frontend` or `--source-only --subset native` to `bun run verify` for a source subset. Release verification rejects partial subsets. The frontend result does not establish binding freshness or replace complete validation; the decision is recorded in [ADR 0004](adr/0004-tauri-specta-command-bindings.md).
- `bun run prebuild-check` uses the workspace `checkProductProjections` in `../release/projections.ts` for source alignment and validates generated bindings, Payload build receipts, archives and native inputs. Missing receipts require preparation, not a bypass.
- `just release::build <platform>` runs the product coordinator. Its process lock spans preparation, release verification, compilation, signing, bundling and artifact recording. Product Release integration tests run separately with `just release::test` and require the mod's .NET SDK.

## Reproducible Inputs

- Workspace `VERSION` is the authored product version. `synchronizeVersions` in `../release/version-sync.ts` projects it into package.json, Tauri and Cargo; `assertVersionsAreAligned` rejects drift.
- `RELEASE_PLATFORMS` in `../release/release-platforms.ts` owns target triples, bundle layout, Tauri overlays, resource ZIPs and updater keys.
- The workspace Payload Inventory drives managed copying, ZIP admission and Rust file ownership. Runtime-only and retired entries cannot ship; dependency ownership does not authorize deleting user data or foreign plugins.
- `ensureNativeRecorderInput` in `../release/desktop/native-recorder-input.ts` reuses current native inputs or invokes the mod-owned producer in isolated staging. `verifyNativeRecorderInput` validates the final artifact inventory before the product coordinator promotes any Payload directories.
- `listPayloadFiles`, `buildZipBuffer` and `writeDeterministicZip` in `../release/payload/payload-zip.ts` create deterministic unsigned ZIPs and checksum manifests. `validatePayloadZip` enforces staging/archive agreement. The coordinator additionally seals source, Managed, seed and output hashes in the Payload build receipt; regenerating a ZIP cannot make stale provenance current.

## Packaging And Signing

`runReleasePrechecks` in `scripts/bundle.ts` requires the active product build lock and runs the platform release verification gate. It never chooses a separate version or prepares a second archive.

On macOS, producer inputs are arm64, deployment target 12.0, system-linked, ABI-complete, loadable and ad-hoc signed. The installer verifies their inventory, signs nested Mach-O code and bundles inside-out with the official identity, repacks the signed copy, and packages/notarizes the outer installer. SourceForBuild remains unsigned provenance; final distribution hashes live in the artifact manifest. See [ADR-0006](adr/0006-native-replay-recorder-signing.md).

`loadUpdaterSigningEnv` and `loadMacosDeveloperIdEnv` in `scripts/bundle.ts` read each signing value from the environment, else from the files staged in `BPP_SIGNING_SECRETS_DIR`; without that directory only exported values count, except that `loadAppleSigningIdentityEnv` falls back to the only Developer ID Application identity in the keychain. `assertMacosTrampolineStub` in `scripts/checks/prebuild-check.ts` independently verifies the trampoline architecture and deployment target.

### Proton community packages

RPM, DEB and AppImage bundle the same community Payload, including the D3D11 capture plugin and the Linux recording host. The [recording setup](../../README.md#回放录屏) covers the runtime FFmpeg requirement.

Install the [Tauri system dependencies](https://tauri.app/start/prerequisites/#linux), `7zip`, the locked workspace toolchains and LLVM-MinGW on the build host. Set `BPP_MANAGED_PATH` to the Windows game's `TheBazaar_Data/Managed` directory. For LLVM-MinGW, add the tools to PATH or set `BPP_PROTON_CXX` to the absolute compiler path. From the repository root, run `bun install --frozen-lockfile` and `just installer::check`.

All three package recipes run `proton-prepare`. The Windows Platform Release Manifest, Steam Game Status and `windows-online` lock must agree with the checkout's version and game assembly digest. The script checks the upstream installer size and SHA-256 before extracting its Payload and building the community Mod.

#### Proton prototype RPM

On x86-64 Fedora with RPM tooling, run `just installer::proton-rpm`. Tauri writes the package to `src-tauri/target/release/bundle/rpm/`. Verify it with `rpm -K --nosignature <file.rpm>` and run the [Steam Proton acceptance checks](../../docs/development.md#linux-steam-proton).

#### Proton prototype DEB

On Debian 12 amd64 with `dpkg-deb`, run `just installer::proton-deb`. The Debian build sets the runtime baseline for the bundled executable. Tauri writes the DEB to `src-tauri/target/release/bundle/deb/`. Check the package with `dpkg-deb --info <file.deb>` and verify installation and executable startup on Debian.

#### Proton prototype AppImage

On an x86-64 Linux build host, run `just installer::proton-appimage`. Tauri writes the bundle to `src-tauri/target/release/bundle/appimage/`. Check startup on each target distribution using the [AppImage instructions](../../README_en.md#install). Record whether the test used a FUSE mount or extraction.

Push the `proton-v<VERSION>` tag at the candidate commit to start the [community release checks](../../docs/development.md#linux-steam-proton). Review the results before publishing the packages and `SHA256SUMS` together in the community fork's Releases. Use `proton-v<VERSION>-r<N>` for community revisions of the same product version. The `v*` release trigger remains reserved for the official Product Release.

## Artifact And Upload Contract

`createArtifactManifest` in `../release/desktop/artifact-manifest.ts` is called by the product coordinator only after packaging and source/Git revalidation. It records one complete installer/updater pair and the signed Managed Payload zip for every desktop release, the sealed Payload receipt, Git identity, sizes, hashes and signature content. Failed builds remove the previous receipt; there is no standalone command to create a receipt for leftover bundles.

`validateArtifactManifest` rejects dirty or changed release inputs, mismatched versions/commits, and modified artifacts before upload. The uploader freezes every file before making any remote write. Platform uploads publish nothing; the workspace coordinator promotes both Lockstep Platforms (Windows and macOS) together, or one platform (`promote --platform`), as specified in the [product release guide](../../docs/release.md).

Credentials, retry behavior and website deployment ordering are specified in the [product release guide](../../docs/release.md).
