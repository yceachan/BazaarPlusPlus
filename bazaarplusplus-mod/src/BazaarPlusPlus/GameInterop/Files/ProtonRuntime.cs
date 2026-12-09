#nullable enable
using System.Runtime.InteropServices;

namespace BazaarPlusPlus.GameInterop.Files;

internal static class ProtonRuntime
{
    private static readonly Lazy<bool> Active = new(() =>
    {
        if (
            !RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
            || string.IsNullOrWhiteSpace(
                Environment.GetEnvironmentVariable("STEAM_COMPAT_DATA_PATH")
            )
        )
            return false;

        var ntdll = GetModuleHandle("ntdll.dll");
        return ntdll != IntPtr.Zero && GetProcAddress(ntdll, "wine_get_version") != IntPtr.Zero;
    });

    internal static bool IsActive => Active.Value;

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr GetModuleHandle(string moduleName);

    [DllImport("kernel32.dll", ExactSpelling = true, CharSet = CharSet.Ansi)]
    private static extern IntPtr GetProcAddress(IntPtr module, string name);
}
