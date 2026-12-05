import { Copy, DownloadCloud, Folder, Play, RefreshCw } from 'lucide-react';
import { Button } from '@bazaarplusplus/ui';
import { useI18n } from '../../i18n/LocaleProvider';
import type {
  InstallPageSnapshot,
  InstallWorkflowIntents
} from './installWorkflow';
import type { ProtonStatus } from './useProtonLaunchStatus';

export function PrimaryInstallActionButton({
  snapshot,
  intents,
  descriptionId,
  descriptionText,
  protonStatus,
  onCopyProtonOptions
}: {
  snapshot: Extract<InstallPageSnapshot, { phase: 'ready' }>;
  intents: InstallWorkflowIntents;
  descriptionId?: string;
  descriptionText?: string;
  protonStatus?: ProtonStatus;
  onCopyProtonOptions?: () => void;
}) {
  const { t } = useI18n();
  const primary = snapshot.primaryAction;
  const mode = primary.mode;
  const isLaunch = mode === 'launch';
  const isChoose = mode === 'choose-directory';
  const isRepair = mode === 'repair';
  const proton = isLaunch ? protonStatus : undefined;
  const gameRunning = proton === 'running';
  const starting = proton !== undefined && primary.running && !gameRunning;
  const needsOptions = proton === 'needs_options' && !starting;
  const label = isChoose
    ? t('actionChooseDirectory')
    : isLaunch
      ? t(
          gameRunning
            ? 'gameRunning'
            : starting
              ? 'gameStarting'
              : needsOptions
                ? 'protonCopyOptions'
                : 'launchGame'
        )
      : isRepair
        ? t('actionReinstall')
        : t('actionInstall');
  const Icon = needsOptions
    ? Copy
    : isChoose
      ? Folder
      : isLaunch
        ? Play
        : isRepair
          ? RefreshCw
          : DownloadCloud;
  const disabled =
    primary.disabled ||
    gameRunning ||
    proton === 'checking' ||
    proton === 'unavailable';
  const explainDisabled = disabled && !primary.running;

  const onClick = () => {
    if (isChoose) {
      void intents.chooseDirectory();
      return;
    }
    if (isLaunch) {
      if (needsOptions) {
        onCopyProtonOptions?.();
        return;
      }
      void intents.launch();
      return;
    }
    intents.requestInstall();
  };

  return (
    <Button
      variant="primary"
      disabled={disabled}
      busy={primary.running && !gameRunning}
      icon={<Icon aria-hidden="true" />}
      aria-describedby={
        explainDisabled && descriptionId ? descriptionId : undefined
      }
      title={explainDisabled ? descriptionText : undefined}
      onClick={onClick}
    >
      {label}
    </Button>
  );
}
