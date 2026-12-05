import { useEffect, useState } from 'react';
import { commandClient } from '../../api/commandClient';
import type { ProtonLaunchStatus } from '../../types/generated/commands';

export type ProtonStatus = ProtonLaunchStatus | 'checking' | 'unavailable';

export function useProtonLaunchStatus(gamePath: string | null): ProtonStatus {
  const [result, setResult] = useState<{
    gamePath: string;
    status: ProtonStatus;
  } | null>(null);
  useEffect(() => {
    if (!gamePath) return;
    let active = true;
    let timer: ReturnType<typeof setTimeout>;
    const check = async () => {
      const status = await commandClient
        .getProtonLaunchStatus(gamePath)
        .catch(() => 'unavailable' as const);
      if (active) {
        setResult({ gamePath, status });
        timer = setTimeout(() => void check(), 1000);
      }
    };
    void check();
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [gamePath]);
  return result?.gamePath === gamePath ? result.status : 'checking';
}
