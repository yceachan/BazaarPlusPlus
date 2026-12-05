import { Copy, Check, Folder } from 'lucide-react';
import { useState } from 'react';
import { Button, Badge, StatusBanner } from '@bazaarplusplus/ui';
import { useI18n } from '../../i18n/LocaleProvider';
import brandMark from '../../../static/brand/bpp-mark.svg';
import { PrimaryInstallActionButton } from './PrimaryInstallActionButton';
import { presentInstallWarning } from './installProblems';
import { isLinuxPlatform } from '../shared/platform';
import { hasTauriRuntime } from '../../api/runtime';
import { useProtonLaunchStatus } from './useProtonLaunchStatus';
import type {
  InstallPageSnapshot,
  InstallWorkflowIntents
} from './installWorkflow';

const PROTON_LAUNCH_OPTIONS = 'WINEDLLOVERRIDES="winhttp.dll=n,b" %command%';

export function InstallStatusPanel({
  snapshot,
  intents,
  appVersion
}: {
  snapshot: Extract<InstallPageSnapshot, { phase: 'ready' }>;
  intents: InstallWorkflowIntents;
  appVersion: string;
}) {
  const { t } = useI18n();
  const [copied, setCopied] = useState<'path' | 'proton' | null>(null);
  const state = snapshot.data;
  const installed = state.mod_state.installed;
  const healthy = state.mod_state.ready;
  const needsReinstall = installed && !state.mod_state.ready;
  const status = healthy
    ? { tone: 'ok' as const, label: t('installed') }
    : needsReinstall
      ? { tone: 'warn' as const, label: t('modNeedsReinstall') }
      : { tone: 'neutral' as const, label: t('notInstalled') };
  const selectedPath = state.selected_game_path;
  const linux = hasTauriRuntime() && isLinuxPlatform();
  const proton = useProtonLaunchStatus(linux && healthy ? selectedPath : null);
  const description =
    linux && healthy && proton === 'needs_options'
      ? t('protonMissingOptions')
      : linux && healthy && proton === 'unavailable'
        ? t('protonStatusUnavailable')
        : healthy
          ? t('installOverviewHealthyShort')
          : needsReinstall
            ? t('installOverviewUpdateDescription')
            : t('installOverviewNotInstalledDescription');
  const copy = async (value: string | null, target: 'path' | 'proton') => {
    if (!value) return;
    await navigator.clipboard.writeText(value);
    setCopied(target);
    window.setTimeout(() => setCopied(null), 1600);
  };

  return (
    <>
      <section className="bpp-panel">
        <div className="bpp-install-status-top">
          <img
            src={brandMark}
            alt=""
            className="bpp-install-status-logo"
            draggable={false}
          />
          <div className="bpp-install-status-name">
            <p className="bpp-install-status-title">
              BazaarPlusPlus
              <Badge tone={status.tone}>{status.label}</Badge>
            </p>
            <p
              id="install-hero-description"
              className="bpp-install-status-description"
            >
              {description}
            </p>
          </div>
          <PrimaryInstallActionButton
            snapshot={snapshot}
            intents={intents}
            descriptionId="install-hero-description"
            descriptionText={description}
            protonStatus={linux ? proton : undefined}
            onCopyProtonOptions={() =>
              void copy(PROTON_LAUNCH_OPTIONS, 'proton')
            }
          />
        </div>

        <div className={linux ? 'bpp-kv bpp-proton-details' : 'bpp-kv'}>
          <span className="bpp-kv-key">
            {t('installationDirectoryHeading')}
          </span>
          <span
            className={
              selectedPath
                ? 'bpp-kv-value bpp-mono bpp-selectable'
                : 'bpp-kv-value is-empty'
            }
            title={selectedPath ?? undefined}
          >
            {selectedPath ?? t('gamePathEmpty')}
          </span>
          <span className="bpp-kv-actions">
            <Button
              variant="ghost"
              size="icon-sm"
              disabled={!selectedPath}
              onClick={() => void copy(selectedPath, 'path')}
              title={copied === 'path' ? t('pathCopied') : t('copyPath')}
              aria-label={copied === 'path' ? t('pathCopied') : t('copyPath')}
              icon={copied === 'path' ? <Check /> : <Copy />}
            />
            <Button
              variant="ghost"
              size="sm"
              disabled={!snapshot.actions.chooseDirectory}
              onClick={() => void intents.chooseDirectory()}
              icon={<Folder />}
            >
              {t('selectDirectory')}
            </Button>
          </span>

          <span className="bpp-kv-key">{t('applicationVersionHeading')}</span>
          <span
            className={
              linux
                ? 'bpp-kv-value bpp-tnum gap-x-2 gap-y-1'
                : 'bpp-kv-value bpp-tnum'
            }
          >
            {appVersion}
            <Badge
              tone="neutral"
              dot={false}
              className={linux ? undefined : 'ml-2'}
            >
              {linux
                ? t('protonBuild')
                : import.meta.env.DEV
                  ? t('developmentBuild')
                  : t('stableBuild')}
            </Badge>
          </span>
          <span />

          {linux && selectedPath && (
            <>
              <span className="bpp-kv-key">{t('protonLaunchOptions')}</span>
              <code className="bpp-kv-value bpp-mono bpp-selectable">
                {PROTON_LAUNCH_OPTIONS}
              </code>
              <span className="bpp-kv-actions">
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => void copy(PROTON_LAUNCH_OPTIONS, 'proton')}
                  icon={copied === 'proton' ? <Check /> : <Copy />}
                >
                  {copied === 'proton' ? t('pathCopied') : t('copy')}
                </Button>
              </span>
            </>
          )}
        </div>
      </section>

      {state.warnings.length > 0 && (
        <StatusBanner
          tone="warning"
          message={
            <ul className="m-0 flex list-none flex-col gap-1 p-0">
              {state.warnings.map((warning) => (
                <li key={warning.code}>{presentInstallWarning(warning, t)}</li>
              ))}
            </ul>
          }
        />
      )}
    </>
  );
}
