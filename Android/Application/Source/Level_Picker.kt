package com.liminal.backrooms.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AllInclusive
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Map
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.AppLang
import com.liminal.backrooms.BiomeLockOpt
import com.liminal.backrooms.LevelCatalog
import com.liminal.backrooms.LevelInfo
import com.liminal.backrooms.LocalAppStrings

enum class LevelFilter { ALL, SAFE, HAZARDOUS, EXTREME }

/** Returns a semantic UI color for a level's hazard tier. */
fun levelHazardColor(info: LevelInfo): Color = when {
    info.isExtreme -> LiminalColors.EmergencyCrimson
    info.isSafe -> LiminalColors.SignalGreen
    else -> LiminalColors.HazardOrange
}

/** Compact canonical level badge for room cards and status strips. */
@Composable
fun LevelBadgePill(
    biomeLock: BiomeLockOpt,
    lang: AppLang,
    modifier: Modifier = Modifier
) {
    val info = biomeLock.levelInfo
    val shape = RoundedCornerShape(2.dp)
    if (info == null) {
        Box(
            modifier = modifier
                .clip(shape)
                .background(LiminalColors.AmberGlow)
                .border(0.8.dp, LiminalColors.AmberDim, shape)
                .padding(horizontal = 5.dp, vertical = 2.dp)
        ) {
            Text(
                text = if (lang == AppLang.EN) "AUTO · 25" else "OTO · 25",
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 8.5.sp,
                letterSpacing = 0.7.sp,
                color = LiminalColors.AmberPhosphor,
                maxLines = 1
            )
        }
    } else {
        val accent = info.accentColor
        val hzColor = levelHazardColor(info)
        Row(
            modifier = modifier
                .clip(shape)
                .background(accent.copy(alpha = 0.14f))
                .border(0.8.dp, accent.copy(alpha = 0.65f), shape)
                .padding(horizontal = 5.dp, vertical = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(5.dp)
                    .clip(RoundedCornerShape(1.dp))
                    .background(accent)
            )
            Text(
                text = info.code,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 8.5.sp,
                letterSpacing = 0.6.sp,
                color = accent,
                maxLines = 1
            )
            Text(
                text = info.name(lang),
                fontFamily = MonoFamily,
                fontSize = 8.sp,
                color = LiminalColors.BoneWhite.copy(alpha = 0.88f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Box(
                modifier = Modifier
                    .size(4.dp)
                    .clip(RoundedCornerShape(2.dp))
                    .background(hzColor)
            )
        }
    }
}

/** Inline selector button showing the selected map (or Auto Infinite Mix) with rule preview. */
@Composable
fun LevelSelectorButton(
    selected: BiomeLockOpt,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    compact: Boolean = false
) {
    val s = LocalAppStrings.current
    val info = selected.levelInfo
    val accent = info?.accentColor ?: LiminalColors.AmberPhosphor
    val shape = RoundedCornerShape(3.dp)

    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(
                Brush.horizontalGradient(
                    listOf(
                        accent.copy(alpha = if (enabled) 0.16f else 0.08f),
                        Color(0xB811140E)
                    )
                )
            )
            .border(
                width = 1.dp,
                color = if (enabled) accent.copy(alpha = 0.62f) else LiminalColors.HairlineSubtle,
                shape = shape
            )
            .clickable(enabled = enabled, onClick = onClick),
        verticalAlignment = Alignment.CenterVertically
    ) {
        // Left vertical level color strip
        Box(
            modifier = Modifier
                .width(4.dp)
                .height(if (compact) 46.dp else 62.dp)
                .background(accent.copy(alpha = if (enabled) 1f else 0.5f))
        )

        Column(
            modifier = Modifier
                .weight(1f)
                .padding(horizontal = 10.dp, vertical = if (compact) 5.dp else 7.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                if (info == null) {
                    Icon(
                        imageVector = Icons.Rounded.AllInclusive,
                        contentDescription = null,
                        tint = accent,
                        modifier = Modifier.size(13.dp)
                    )
                    Text(
                        text = s.biomeAutoTitle,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = if (compact) 10.sp else 11.sp,
                        letterSpacing = 0.8.sp,
                        color = accent,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false)
                    )
                    StatusPill(s.biomeAutoBadge, LiminalColors.PhosphorCyan)
                } else {
                    Text(
                        text = info.code,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = if (compact) 9.5.sp else 10.5.sp,
                        letterSpacing = 0.9.sp,
                        color = accent
                    )
                    Text(
                        text = "· ${info.name(s.lang)}",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = if (compact) 9.5.sp else 10.5.sp,
                        color = LiminalColors.BoneWhite,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false)
                    )
                    StatusPill(info.hazard(s.lang), levelHazardColor(info))
                }
            }
            Text(
                text = info?.rule(s.lang) ?: s.biomeAutoDesc,
                fontFamily = MonoFamily,
                fontSize = if (compact) 8.5.sp else 9.5.sp,
                lineHeight = if (compact) 11.sp else 13.sp,
                color = LiminalColors.BoneMuted,
                maxLines = if (compact) 1 else 2,
                overflow = TextOverflow.Ellipsis
            )
        }

        Row(
            modifier = Modifier
                .padding(end = 9.dp)
                .clip(RoundedCornerShape(2.dp))
                .background(if (enabled) accent.copy(alpha = 0.16f) else Color.Transparent)
                .border(
                    width = if (enabled) 0.8.dp else 0.dp,
                    color = if (enabled) accent.copy(alpha = 0.55f) else Color.Transparent,
                    shape = RoundedCornerShape(2.dp)
                )
                .padding(horizontal = if (compact) 5.dp else 7.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            if (enabled) {
                Icon(
                    imageVector = Icons.Rounded.Map,
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(12.dp)
                )
                if (!compact) {
                    Text(
                        text = s.levelPickerBtn,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 8.5.sp,
                        letterSpacing = 0.7.sp,
                        color = accent
                    )
                }
                Icon(
                    imageVector = Icons.Rounded.ChevronRight,
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(13.dp)
                )
            } else {
                Icon(
                    imageVector = Icons.Rounded.Lock,
                    contentDescription = null,
                    tint = LiminalColors.BoneFaint,
                    modifier = Modifier.size(12.dp)
                )
            }
        }
    }
}

/** Full-screen VHS/Found-Footage 25-level visual picker modal with category filters and rule preview. */
@Composable
fun LevelPickerModal(
    selected: BiomeLockOpt,
    onSelect: (BiomeLockOpt) -> Unit,
    onDismiss: () -> Unit
) {
    val s = LocalAppStrings.current
    var filter by remember { mutableStateOf(LevelFilter.ALL) }
    var draft by remember(selected) { mutableStateOf(selected) }

    val filteredLevels = remember(filter) {
        when (filter) {
            LevelFilter.ALL -> LevelCatalog.ALL
            LevelFilter.SAFE -> LevelCatalog.ALL.filter { it.isSafe }
            LevelFilter.HAZARDOUS -> LevelCatalog.ALL.filter { !it.isSafe && !it.isExtreme }
            LevelFilter.EXTREME -> LevelCatalog.ALL.filter { it.isExtreme }
        }
    }

    val draftInfo = draft.levelInfo
    val footerAccent = draftInfo?.accentColor ?: LiminalColors.AmberPhosphor

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xC2050704))
            .clickable(onClick = onDismiss)
            .padding(horizontal = 20.dp, vertical = 12.dp),
        contentAlignment = Alignment.Center
    ) {
        TacticalPanel(
            modifier = Modifier
                .fillMaxWidth(0.95f)
                .fillMaxHeight(0.94f)
                .clickable(enabled = false) {},
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = LiminalColors.AmberPhosphor.copy(alpha = 0.72f)
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                // Header
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Map,
                            contentDescription = null,
                            tint = LiminalColors.AmberPhosphor,
                            modifier = Modifier.size(18.dp)
                        )
                        Text(
                            text = s.levelPickerTitle,
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Black,
                            fontSize = 14.sp,
                            letterSpacing = 1.6.sp,
                            color = LiminalColors.AmberPhosphor
                        )
                        StatusPill("${filteredLevels.size}/25", LiminalColors.PhosphorCyan)
                    }
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(RoundedCornerShape(3.dp))
                            .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                            .clickable(onClick = onDismiss),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = s.close,
                            tint = LiminalColors.BoneMuted,
                            modifier = Modifier.size(16.dp)
                        )
                    }
                }

                HazardStripeBar(height = 2.dp)

                // Category Filters
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    TacticalChip(
                        text = "${s.filterAll} (25)",
                        selected = filter == LevelFilter.ALL,
                        onClick = { filter = LevelFilter.ALL },
                        accent = LiminalColors.AmberPhosphor
                    )
                    TacticalChip(
                        text = "${s.filterSafe} (${LevelCatalog.SAFE_COUNT})",
                        selected = filter == LevelFilter.SAFE,
                        onClick = { filter = LevelFilter.SAFE },
                        accent = LiminalColors.SignalGreen
                    )
                    TacticalChip(
                        text = "${s.filterHazardous} (${LevelCatalog.HAZARDOUS_COUNT})",
                        selected = filter == LevelFilter.HAZARDOUS,
                        onClick = { filter = LevelFilter.HAZARDOUS },
                        accent = LiminalColors.HazardOrange
                    )
                    TacticalChip(
                        text = "${s.filterExtreme} (${LevelCatalog.EXTREME_COUNT})",
                        selected = filter == LevelFilter.EXTREME,
                        onClick = { filter = LevelFilter.EXTREME },
                        accent = LiminalColors.EmergencyCrimson
                    )
                }

                // Scrollable 25-Map Grid
                LazyVerticalGrid(
                    columns = GridCells.Adaptive(minSize = 235.dp),
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    contentPadding = PaddingValues(vertical = 2.dp)
                ) {
                    // Pinned Auto (Infinite Mix) Card on ALL filter
                    if (filter == LevelFilter.ALL) {
                        item(key = "auto_mix", span = { GridItemSpan(maxLineSpan) }) {
                            AutoInfiniteMixCard(
                                selected = draft == BiomeLockOpt.AUTO,
                                onClick = { draft = BiomeLockOpt.AUTO }
                            )
                        }
                    }

                    items(filteredLevels, key = { it.id }) { info ->
                        val opt = BiomeLockOpt.fromIdx(info.id)
                        LevelPickerCard(
                            info = info,
                            selected = draft == opt,
                            onClick = { draft = opt }
                        )
                    }
                }

                // Bottom Rule Preview & Confirm Bar
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(3.dp))
                        .background(Color(0xD80A0D09))
                        .border(1.dp, footerAccent.copy(alpha = 0.52f), RoundedCornerShape(3.dp))
                        .padding(horizontal = 10.dp, vertical = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Box(
                        modifier = Modifier
                            .width(3.dp)
                            .height(34.dp)
                            .background(footerAccent)
                    )
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(2.dp)
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            Text(
                                text = if (draftInfo != null) {
                                    "${draftInfo.code} · ${draftInfo.name(s.lang)}"
                                } else {
                                    s.biomeAutoTitle
                                },
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 10.5.sp,
                                color = footerAccent,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            if (draftInfo != null) {
                                StatusPill(draftInfo.hazard(s.lang), levelHazardColor(draftInfo))
                            }
                        }
                        Text(
                            text = draftInfo?.rule(s.lang) ?: s.biomeAutoDesc,
                            fontFamily = MonoFamily,
                            fontSize = 9.5.sp,
                            lineHeight = 13.sp,
                            color = LiminalColors.BoneWhite.copy(alpha = 0.92f),
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                    TacticalButton(
                        text = s.cancel,
                        onClick = onDismiss,
                        accent = LiminalColors.BoneMuted,
                        height = 34.dp,
                        fontSize = 10.sp
                    )
                    TacticalButton(
                        text = s.selectConfirm,
                        icon = Icons.Rounded.Check,
                        accent = footerAccent,
                        filled = true,
                        height = 34.dp,
                        fontSize = 10.sp,
                        onClick = {
                            onSelect(draft)
                            onDismiss()
                        }
                    )
                }
            }
        }
    }
}

@Composable
private fun AutoInfiniteMixCard(
    selected: Boolean,
    onClick: () -> Unit
) {
    val s = LocalAppStrings.current
    val accent = LiminalColors.AmberPhosphor
    val shape = RoundedCornerShape(3.dp)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(
                Brush.horizontalGradient(
                    listOf(
                        if (selected) accent.copy(alpha = 0.24f) else Color(0x9A181C13),
                        if (selected) LiminalColors.PhosphorCyan.copy(alpha = 0.14f) else Color(0x8812160F)
                    )
                )
            )
            .border(
                width = if (selected) 1.6.dp else 1.dp,
                color = if (selected) accent else LiminalColors.HairlineAmber,
                shape = shape
            )
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 9.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Box(
            modifier = Modifier
                .size(30.dp)
                .clip(RoundedCornerShape(3.dp))
                .background(accent.copy(alpha = if (selected) 0.3f else 0.14f))
                .border(1.dp, accent.copy(alpha = 0.7f), RoundedCornerShape(3.dp)),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = Icons.Rounded.AllInclusive,
                contentDescription = null,
                tint = accent,
                modifier = Modifier.size(18.dp)
            )
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                Text(
                    text = s.biomeAutoTitle,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Black,
                    fontSize = 11.5.sp,
                    letterSpacing = 1.sp,
                    color = accent
                )
                StatusPill(s.biomeAutoBadge, LiminalColors.PhosphorCyan)
            }
            Text(
                text = s.biomeAutoDesc,
                fontFamily = MonoFamily,
                fontSize = 9.5.sp,
                color = LiminalColors.BoneWhite.copy(alpha = 0.86f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
        if (selected) {
            Box(
                modifier = Modifier
                    .size(22.dp)
                    .clip(RoundedCornerShape(3.dp))
                    .background(accent),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    imageVector = Icons.Rounded.Check,
                    contentDescription = null,
                    tint = LiminalColors.ObsidianDeep,
                    modifier = Modifier.size(14.dp)
                )
            }
        }
    }
}

@Composable
private fun LevelPickerCard(
    info: LevelInfo,
    selected: Boolean,
    onClick: () -> Unit
) {
    val s = LocalAppStrings.current
    val accent = info.accentColor
    val hzColor = levelHazardColor(info)
    val shape = RoundedCornerShape(3.dp)

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(
                if (selected) accent.copy(alpha = 0.16f) else Color(0x9E121610)
            )
            .border(
                width = if (selected) 1.6.dp else 1.dp,
                color = if (selected) accent else accent.copy(alpha = 0.34f),
                shape = shape
            )
            .clickable(onClick = onClick)
    ) {
        // Left color accent strip
        Box(
            modifier = Modifier
                .width(5.dp)
                .height(92.dp)
                .background(accent)
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(horizontal = 9.dp, vertical = 7.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            // Top code + hazard chip + check
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    modifier = Modifier.weight(1f)
                ) {
                    Text(
                        text = info.code,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 10.sp,
                        letterSpacing = 0.8.sp,
                        color = accent,
                        maxLines = 1
                    )
                    if (info.hasOpenSky) {
                        Icon(
                            imageVector = Icons.Rounded.WbSunny,
                            contentDescription = s.openSkyBadge,
                            tint = LiminalColors.AmberPhosphor.copy(alpha = 0.8f),
                            modifier = Modifier.size(10.dp)
                        )
                    }
                    StatusPill(info.hazard(s.lang), hzColor)
                }
                if (selected) {
                    Box(
                        modifier = Modifier
                            .size(16.dp)
                            .clip(RoundedCornerShape(2.dp))
                            .background(accent),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Check,
                            contentDescription = null,
                            tint = LiminalColors.ObsidianDeep,
                            modifier = Modifier.size(11.dp)
                        )
                    }
                }
            }

            // Title
            Text(
                text = info.name(s.lang),
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 11.sp,
                color = LiminalColors.BoneWhite,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )

            // Survival rule preview
            Text(
                text = info.rule(s.lang),
                fontFamily = MonoFamily,
                fontSize = 8.8.sp,
                lineHeight = 12.sp,
                color = LiminalColors.BoneMuted,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis
            )

            // Resident entities preview line
            Spacer(Modifier.height(1.dp))
            if (info.entities.isEmpty()) {
                Text(
                    text = s.noEntitiesBadge,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 7.8.sp,
                    letterSpacing = 0.7.sp,
                    color = LiminalColors.SignalGreen
                )
            } else {
                val names = info.entities.joinToString(" · ") { id ->
                    LevelCatalog.getEntity(id).name(s.lang)
                }
                Text(
                    text = names,
                    fontFamily = MonoFamily,
                    fontSize = 7.8.sp,
                    color = if (info.entities.all { LevelCatalog.getEntity(it).isFriendly }) {
                        LiminalColors.SignalGreen
                    } else {
                        LiminalColors.BoneFaint
                    },
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
    }
}
