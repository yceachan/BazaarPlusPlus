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
import { readHistoryDatabaseCompatibility } from '../../release/history-database.ts';
import {
  installedManifestPath,
  parseManagedPayloadManifest
} from '../../release/managed-payload.ts';
import { readZipEntries } from '../../release/payload-zip.ts';
import { readProductVersion } from '../../release/product.ts';
import { readGameLibsLock } from '../../release/snapshot-lock.ts';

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
    const entry = readZipEntries(fs.readFileSync(stagedArchive)).find(
      (item) => item.name === manifestPath
    );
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
    fs.renameSync(stagedArchive, path.join(resourceDir, 'BepInEx.zip'));
    console.log(
      `Prepared Windows Payload ${version} for ${adapted.gameVersion}`
    );
  } finally {
    fs.rmSync(staging, { recursive: true, force: true });
  }
}

await prepare();
