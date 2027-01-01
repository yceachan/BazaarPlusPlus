import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import {
  decodeDesktopGameRelease,
  decodeGameStatus,
  DOWNLOAD_PLATFORM_KEYS,
  GAME_STATUS_URL,
  platformManifestPath,
  RELEASE_BASE_URL
} from '../../release/downloads.ts';
import { readHistoryDatabaseCompatibility } from '../../release/desktop/history-database.ts';
import {
  desktopNonManagedPayloadDigest,
  installedManifestPath,
  parseManagedPayloadManifest,
  renderManagedPayloadManifest
} from '../../release/payload/managed-payload.ts';
import { managedDirectoryDigest } from '../../release/snapshots/game-assembly-snapshot.ts';
import { loadNativeArtifactCatalog } from '../../release/desktop/native-recorder-input.ts';
import {
  buildZipBuffer,
  readZipEntries
} from '../../release/payload/payload-zip.ts';
import { readProductVersion } from '../../release/product.ts';
import { readGameLibsLock } from '../../release/snapshots/snapshot-lock.ts';

const windows = DOWNLOAD_PLATFORM_KEYS.windows;
const workspaceRoot = path.resolve(import.meta.dirname, '../..');
const resourceDir = path.join(
  import.meta.dirname,
  '../src-tauri/resources/BepInExSource/linux'
);

async function fetchOfficial(url: string): Promise<Response> {
  const response = await fetch(url, {
    redirect: 'error',
    signal: AbortSignal.timeout(60_000)
  });
  if (!response.ok) throw new Error(`HTTP ${response.status} from ${url}`);
  return response;
}

async function prepare(): Promise<void> {
  if (process.platform !== 'linux' || process.arch !== 'x64')
    throw new Error('The Proton RPM build requires Linux x86-64');

  const version = readProductVersion(workspaceRoot);
  const [release, status] = await Promise.all([
    fetchOfficial(`${RELEASE_BASE_URL}/${platformManifestPath(windows)}`).then(
      (response) => response.json()
    ),
    fetchOfficial(GAME_STATUS_URL).then((response) => response.json())
  ]);
  const manifest = release as {
    version?: unknown;
    downloads?: Record<
      string,
      { url?: unknown; size?: unknown; sha256?: unknown }
    >;
  } | null;
  if (manifest?.version !== version)
    throw new Error(
      `Checkout VERSION ${version} must match the published Windows release (${String(manifest?.version)})`
    );

  const adapted = decodeDesktopGameRelease(release, windows);
  const online = decodeGameStatus(status)?.windows;
  const locked = readGameLibsLock(workspaceRoot).entries['windows-online'];
  if (
    !adapted ||
    adapted.managedSha256 !== online?.managedSha256 ||
    adapted.managedSha256 !== locked?.sha256
  )
    throw new Error(
      'Published Windows Payload, Steam Game Status and windows-online must agree on the game code digest'
    );

  const managed = process.env.BPP_MANAGED_PATH;
  if (!managed || managedDirectoryDigest(managed) !== locked.sha256)
    throw new Error(
      'Set BPP_MANAGED_PATH to a Managed directory matching windows-online'
    );

  const installer = manifest.downloads?.[windows];
  if (
    typeof installer?.url !== 'string' ||
    !installer.url.startsWith(
      `${RELEASE_BASE_URL}/${version}/${windows}/installer/`
    ) ||
    typeof installer.size !== 'number' ||
    !Number.isSafeInteger(installer.size) ||
    installer.size <= 0 ||
    typeof installer.sha256 !== 'string' ||
    !/^[a-f0-9]{64}$/.test(installer.sha256)
  )
    throw new Error(
      'Invalid Windows installer download in the Platform Release Manifest'
    );

  const bytes = Buffer.from(
    await (await fetchOfficial(installer.url)).arrayBuffer()
  );
  if (
    bytes.length !== installer.size ||
    createHash('sha256').update(bytes).digest('hex') !== installer.sha256
  )
    throw new Error(
      'Windows installer failed its published size or SHA-256 check'
    );

  fs.mkdirSync(resourceDir, { recursive: true });
  const staging = fs.mkdtempSync(path.join(resourceDir, 'BepInEx.zip.tmp-'));
  try {
    const setup = path.join(staging, 'setup.exe');
    fs.writeFileSync(setup, bytes);
    const stagedArchive = path.join(staging, 'BepInEx.zip');
    const archiveFd = fs.openSync(stagedArchive, 'wx');
    try {
      execFileSync('7z', ['e', '-so', setup, 'BepInExSource/BepInEx.zip'], {
        stdio: ['ignore', archiveFd, 'inherit']
      });
    } finally {
      fs.closeSync(archiveFd);
    }
    const manifestPath = installedManifestPath('windows');
    const entries = readZipEntries(fs.readFileSync(stagedArchive));
    const entry = entries.find((item) => item.name === manifestPath);
    if (!entry)
      throw new Error('The Windows Payload lacks its Managed Payload Manifest');
    const payload = parseManagedPayloadManifest(entry.data.toString('utf8'));
    if (payload.version !== version || payload.platformKey !== windows)
      throw new Error(
        `Expected Windows Payload ${version}, got ${payload.platformKey} ${payload.version}`
      );
    const compatibility = readHistoryDatabaseCompatibility(
      path.join(
        import.meta.dirname,
        '../src-tauri/history-database-compatibility.json'
      )
    );
    if (
      !compatibility.supportedUserVersions.includes(
        payload.historyDatabaseUserVersion
      )
    )
      throw new Error(
        `Windows Payload history schema ${payload.historyDatabaseUserVersion} is unsupported by this installer`
      );
    const modRoot = path.join(workspaceRoot, 'bazaarplusplus-mod');
    const modOutput = path.join(staging, 'community-mod');
    execFileSync(
      'dotnet',
      [
        'build',
        'src/BazaarPlusPlus/BazaarPlusPlus.csproj',
        '-c',
        'Release',
        '--output',
        modOutput,
        '-p:RestoreLockedMode=true',
        '-p:BppSnapshotPlatform=windows',
        '-p:BppPayloadPlatform=windows',
        `-p:ManagedPath=${path.resolve(managed)}`
      ],
      { cwd: modRoot, stdio: 'inherit' }
    );
    for (const assembly of [
      'BazaarPlusPlus.dll',
      'BazaarPlusPlus.Core.dll',
      'BazaarPlusPlus.ModApi.dll',
      'BazaarPlusPlus.Storage.dll'
    ]) {
      const modEntry = entries.find(
        (item) => item.name === `BepInEx/plugins/${assembly}`
      );
      if (!modEntry) throw new Error(`The Windows Payload lacks ${assembly}`);
      modEntry.data = fs.readFileSync(path.join(modOutput, assembly));
    }
    const nativePath =
      'TheBazaar_Data/Plugins/x86_64/GfxPluginBppReplayMediaFoundation.dll';
    const native = entries.find((item) => item.name === nativePath);
    if (!native)
      throw new Error('The Windows Payload lacks the Unity replay plugin');
    const nativeOutput = path.join(
      staging,
      'GfxPluginBppReplayMediaFoundation.dll'
    );
    const nativeSource = path.join(
      modRoot,
      'native/windows/BppReplayMediaFoundation.cpp'
    );
    const compiler = process.env.BPP_PROTON_CXX ?? 'x86_64-w64-mingw32-clang++';
    execFileSync(
      compiler,
      [
        '-std=c++17',
        '-O2',
        '-shared',
        '-static',
        '-Wl,--no-insert-timestamp',
        '-DNOMINMAX',
        '-DUNICODE',
        '-D_UNICODE',
        nativeSource,
        '-o',
        nativeOutput,
        '-ld3d11',
        '-ld3dcompiler',
        '-ldxgi',
        '-levr',
        '-lmfplat',
        '-lmfreadwrite',
        '-lmfuuid',
        '-lole32',
        '-lshlwapi'
      ],
      { stdio: 'inherit' }
    );
    const readobj = path.isAbsolute(compiler)
      ? path.join(path.dirname(compiler), 'llvm-readobj')
      : 'llvm-readobj';
    const inspection = execFileSync(
      readobj,
      ['--file-headers', '--coff-exports', nativeOutput],
      { encoding: 'utf8' }
    );
    const exported = [...inspection.matchAll(/^\s+Name: (\S+)$/gm)]
      .map((match) => match[1])
      .sort();
    const catalog = loadNativeArtifactCatalog({ sourceRoot: modRoot });
    const expected = catalog.platforms.windows.artifacts.find(
      (artifact) => artifact.id === 'windows-replay'
    )?.requiredExports;
    if (
      !expected ||
      !inspection.includes('IMAGE_FILE_MACHINE_AMD64') ||
      exported.join('\n') !== [...expected].sort().join('\n')
    )
      throw new Error(
        'The Proton Unity replay plugin does not match the x64 export contract'
      );
    native.data = fs.readFileSync(nativeOutput);

    // The upstream updater also compares the native files in this digest.
    const inventoryRoot = path.join(staging, 'inventory');
    for (const item of entries) {
      if (item.isDirectory) continue;
      const file = path.resolve(inventoryRoot, item.name);
      if (!file.startsWith(inventoryRoot + path.sep))
        throw new Error(`Invalid Windows Payload path ${item.name}`);
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(file, item.data);
    }
    payload.nonManagedPayloadDigest = desktopNonManagedPayloadDigest(
      inventoryRoot,
      'windows'
    );

    const versionEntry = entries.find(
      (item) => item.name === 'BepInEx/plugins/BazaarPlusPlus.version'
    );
    if (!versionEntry)
      throw new Error('The Windows Payload lacks its version marker');
    if (versionEntry.data.toString('utf8').trim() !== version)
      throw new Error(`Expected plain Windows release version ${version}`);
    // Distinguish same-version Proton revisions for Repair. The manifest stays semver.
    const communityDigest = createHash('sha256').update(native.data);
    for (const file of payload.files) {
      if (file.path === versionEntry.name) continue;
      const bundled = entries.find((item) => item.name === file.path);
      if (!bundled) throw new Error(`The Windows Payload lacks ${file.path}`);
      communityDigest.update(bundled.data);
    }
    versionEntry.data = Buffer.from(
      `${version}.prod.proton.${communityDigest.digest('hex').slice(0, 12)}\n`
    );
    for (const file of payload.files) {
      const bundled = entries.find((item) => item.name === file.path);
      if (!bundled) throw new Error(`The Windows Payload lacks ${file.path}`);
      file.size = bundled.data.length;
      file.sha256 = createHash('sha256').update(bundled.data).digest('hex');
    }
    entry.data = Buffer.from(renderManagedPayloadManifest(payload));
    fs.writeFileSync(stagedArchive, buildZipBuffer(entries));
    fs.renameSync(stagedArchive, path.join(resourceDir, 'BepInEx.zip'));
    console.log(
      `Prepared community Proton Payload ${version} for ${adapted.gameVersion}`
    );
  } finally {
    fs.rmSync(staging, { recursive: true, force: true });
  }
}

await prepare();
