export function isWindowsPlatform(): boolean {
  return (
    typeof navigator !== 'undefined' && navigator.userAgent.includes('Windows')
  );
}

export function isLinuxPlatform(): boolean {
  return (
    typeof navigator !== 'undefined' && navigator.userAgent.includes('Linux')
  );
}
