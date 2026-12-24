#nullable enable

using BazaarPlusPlus.Game.Tooltips;
using BazaarPlusPlus.GameInterop.MonsterBoardPreview;
using BazaarPlusPlus.Infrastructure;
using BazaarPlusPlus.Infrastructure.Logging;
using BazaarPlusPlus.Localization;
using HarmonyLib;
using TheBazaar.UI.Tooltips;

namespace BazaarPlusPlus.Patches.Tooltips;

[HarmonyPatch]
internal static class MonsterItemLookupPatch
{
    internal const string SectionKey = "monster-item-lookup";
    private static readonly LocalizedTextSet Hint = new(
        "Right-click to try in Ten-Win Builds",
        "右键联动十胜阵容",
        "右鍵聯動十勝陣容"
    );

    [HarmonyPostfix]
    [HarmonyPatch(typeof(CardTooltipTypeHandler), "RenderCardUI")]
    private static void Render(CardTooltipController controller)
    {
        try
        {
            BppTooltipSections.Hide(controller, SectionKey);
            if (NativeMonsterItemHover.Resolve(controller) != null)
                BppTooltipSections.TryShow(
                    controller,
                    SectionKey,
                    controller.passiveEffectParent,
                    L.Resolve(Hint)
                );
        }
        catch (Exception ex)
        {
            BppLog.WarnEvent(
                new BppLogEvent(
                    BppLogFeatureScope.Tooltips,
                    "tooltips.section.degraded",
                    storm: ["section_id", "reason_code"]
                ),
                ex,
                ("section_id", TooltipSectionId.MonsterItemLookup),
                ("reason_code", TooltipLogReasonCode.RenderException)
            );
        }
    }

    [HarmonyPrefix]
    [HarmonyPatch(typeof(CardTooltipController), nameof(CardTooltipController.ResetValues))]
    private static void Reset(CardTooltipController __instance) =>
        BppTooltipSections.Hide(__instance, SectionKey);

    // Both controllers receive LockTooltip on release, before the overlay host's Update.
    [HarmonyPrefix]
    [HarmonyPatch(typeof(CardTooltipController), nameof(CardTooltipController.LockTooltipToggle))]
    private static bool AllowNativeToggle(CardTooltipController __instance)
    {
        var secondary = NativeMonsterItemHover.RightClicked();
        return secondary == null
            || (__instance != secondary && __instance != secondary.PrimaryTooltipController);
    }
}
