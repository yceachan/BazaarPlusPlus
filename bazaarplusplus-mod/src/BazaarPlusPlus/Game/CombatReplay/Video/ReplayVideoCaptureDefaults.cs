#nullable enable

namespace BazaarPlusPlus.Game.CombatReplay.Video;

internal static class ReplayVideoCaptureDefaults
{
    internal const int FallbackFps = 30;
    internal const int MaxFps = 30;
    internal const int MacNativeFps = 60;
    internal const int WindowsNativeFps = 60;

    internal const int ProtonWidth = 1920;
    internal const int ProtonHeight = 1080;
    internal const int ProtonFps = 60;

    internal static bool TryGetEvenDimensions(
        int sourceWidth,
        int sourceHeight,
        out int width,
        out int height
    )
    {
        width = sourceWidth & ~1;
        height = sourceHeight & ~1;
        return width > 0 && height > 0;
    }
}
