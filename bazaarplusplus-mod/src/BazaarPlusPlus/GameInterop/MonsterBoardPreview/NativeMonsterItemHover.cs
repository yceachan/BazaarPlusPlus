#nullable enable

using BazaarGameClient.Domain.Models.Cards;
using TheBazaar;
using TheBazaar.Tooltips;
using TheBazaar.UI;
using TheBazaar.UI.Tooltips;
using UnityEngine;
using UnityEngine.InputSystem;

namespace BazaarPlusPlus.GameInterop.MonsterBoardPreview;

internal static class NativeMonsterItemHover
{
    internal static CardPreviewItem? Resolve(CardTooltipController secondary)
    {
        var primary = secondary.PrimaryTooltipController;
        if (
            primary == null
            || !primary.IsLocked
            || primary.CurrentTooltipData is not CardTooltipData { Monster: not null }
            || secondary.CurrentTooltipData is not CardTooltipData { CardInstance: ItemCard } data
            || Data.Run?.Player == null
        )
            return null;

        // Pooled previews can share a template. OnHover passes the exact preview's data.
        foreach (var card in primary._monsterBoardTooltip._activeCards)
            if (card != null && ReferenceEquals(card._tooltipData, data))
                return card;
        return null;
    }

    internal static CardTooltipController? RightClicked()
    {
        var mouse = Mouse.current;
        if (mouse == null || !mouse.rightButton.wasReleasedThisFrame)
            return null;

        var parent = Data.TooltipParentComponent;
        var secondary = parent != null ? parent.SecondaryCardTooltipController : null;
        if (secondary == null || Resolve(secondary) is not { } card)
            return null;

        // A delayed tooltip or gamepad selection can outlive the pointer's stay on the card.
        var canvas = card._canvas;
        var camera =
            canvas != null && canvas.renderMode != RenderMode.ScreenSpaceOverlay
                ? canvas.worldCamera
                : null;
        return RectTransformUtility.RectangleContainsScreenPoint(
            card.ParentRect,
            mouse.position.ReadValue(),
            camera
        )
            ? secondary
            : null;
    }
}
