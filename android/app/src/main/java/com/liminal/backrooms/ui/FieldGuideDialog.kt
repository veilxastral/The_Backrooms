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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.MenuBook
import androidx.compose.material.icons.rounded.AccessibilityNew
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Celebration
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FlashlightOn
import androidx.compose.material.icons.rounded.Map
import androidx.compose.material.icons.rounded.Pets
import androidx.compose.material.icons.rounded.Psychology
import androidx.compose.material.icons.rounded.Shield
import androidx.compose.material.icons.rounded.TouchApp
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material.icons.rounded.WaterDrop
import androidx.compose.material.icons.rounded.WbIncandescent
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.EntityInfo
import com.liminal.backrooms.LevelCatalog
import com.liminal.backrooms.LevelInfo
import com.liminal.backrooms.LocalAppStrings

@Composable
fun FieldGuideDialog(onDismiss: () -> Unit) {
    val s = LocalAppStrings.current
    var tab by remember { mutableIntStateOf(0) }
    var levelFilter by remember { mutableStateOf(LevelFilter.ALL) }

    val filteredLevels = remember(levelFilter) {
        when (levelFilter) {
            LevelFilter.ALL -> LevelCatalog.ALL
            LevelFilter.SAFE -> LevelCatalog.ALL.filter { it.isSafe }
            LevelFilter.HAZARDOUS -> LevelCatalog.ALL.filter { !it.isSafe && !it.isExtreme }
            LevelFilter.EXTREME -> LevelCatalog.ALL.filter { it.isExtreme }
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xA6050704))
            .clickable(onClick = onDismiss)
            .padding(horizontal = 20.dp, vertical = 12.dp),
        contentAlignment = Alignment.Center
    ) {
        TacticalPanel(
            modifier = Modifier
                .fillMaxWidth(0.92f)
                .fillMaxHeight(0.92f)
                .clickable(enabled = false) {},
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = LiminalColors.PhosphorCyan.copy(alpha = 0.48f),
            cornerColor = LiminalColors.PhosphorCyan
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(14.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.MenuBook,
                            contentDescription = null,
                            tint = LiminalColors.PhosphorCyan,
                            modifier = Modifier.size(18.dp)
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = "${s.guideTitle} · ASYNC-SOP v3.0",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 14.sp,
                            letterSpacing = 1.5.sp,
                            color = LiminalColors.BoneWhite
                        )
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

                Spacer(Modifier.height(8.dp))
                Row(
                    horizontalArrangement = Arrangement.spacedBy(7.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    TacticalChip(s.guideControlsTab, selected = tab == 0, onClick = { tab = 0 }, accent = LiminalColors.PhosphorCyan)
                    TacticalChip(s.guideLevelsTab, selected = tab == 1, onClick = { tab = 1 }, accent = LiminalColors.AmberPhosphor)
                    TacticalChip("${s.guideEntitiesTab} (${LevelCatalog.ENTITIES.size})", selected = tab == 2, onClick = { tab = 2 }, accent = LiminalColors.EmergencyCrimson)
                    TacticalChip(s.guideSurvivalTab, selected = tab == 3, onClick = { tab = 3 }, accent = LiminalColors.SignalGreen)
                }

                Spacer(Modifier.height(8.dp))
                HazardStripeBar(color = LiminalColors.PhosphorCyan, height = 2.dp)
                Spacer(Modifier.height(8.dp))

                when (tab) {
                    0 -> {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f)
                                .verticalScroll(rememberScrollState()),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            GuideCard(Icons.Rounded.AccessibilityNew, s.guideMoveTitle, s.guideMoveBody, LiminalColors.PhosphorCyan)
                            GuideCard(Icons.Rounded.TouchApp, s.guideLookTitle, s.guideLookBody, LiminalColors.AmberPhosphor)
                            GuideCard(Icons.Rounded.FlashlightOn, s.guideActionTitle, s.guideActionBody, LiminalColors.HazardOrange)
                        }
                    }

                    1 -> {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(bottom = 7.dp),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Map,
                                contentDescription = null,
                                tint = LiminalColors.AmberPhosphor,
                                modifier = Modifier.size(13.dp)
                            )
                            TacticalChip("${s.filterAll} (25)", selected = levelFilter == LevelFilter.ALL, onClick = { levelFilter = LevelFilter.ALL }, accent = LiminalColors.AmberPhosphor)
                            TacticalChip("${s.filterSafe} (${LevelCatalog.SAFE_COUNT})", selected = levelFilter == LevelFilter.SAFE, onClick = { levelFilter = LevelFilter.SAFE }, accent = LiminalColors.SignalGreen)
                            TacticalChip("${s.filterHazardous} (${LevelCatalog.HAZARDOUS_COUNT})", selected = levelFilter == LevelFilter.HAZARDOUS, onClick = { levelFilter = LevelFilter.HAZARDOUS }, accent = LiminalColors.HazardOrange)
                            TacticalChip("${s.filterExtreme} (${LevelCatalog.EXTREME_COUNT})", selected = levelFilter == LevelFilter.EXTREME, onClick = { levelFilter = LevelFilter.EXTREME }, accent = LiminalColors.EmergencyCrimson)
                        }
                        LazyColumn(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                            contentPadding = PaddingValues(bottom = 4.dp)
                        ) {
                            items(filteredLevels, key = { it.id }) { level ->
                                GuideLevelCard(level)
                            }
                        }
                    }

                    2 -> {
                        LazyColumn(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f),
                            verticalArrangement = Arrangement.spacedBy(7.dp),
                            contentPadding = PaddingValues(bottom = 4.dp)
                        ) {
                            items(LevelCatalog.ENTITIES, key = { it.id }) { entity ->
                                GuideEntityCard(entity)
                            }
                        }
                    }

                    else -> {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f)
                                .verticalScroll(rememberScrollState()),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            GuideCard(Icons.Rounded.WaterDrop, s.guideAlmondTitle, s.guideAlmondBody, LiminalColors.PhosphorCyan)
                            GuideCard(Icons.Rounded.Bolt, s.guideFuseTitle, s.guideFuseBody, LiminalColors.AmberPhosphor)
                            GuideCard(Icons.Rounded.WbIncandescent, s.guideFlareTitle, s.guideFlareBody, LiminalColors.SignalGreen)
                            GuideCard(Icons.Rounded.WaterDrop, s.guidePoolTitle, s.guidePoolBody, LiminalColors.PhosphorCyan)
                        }
                    }
                }

                Spacer(Modifier.height(8.dp))
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                    TacticalButton(text = s.close, onClick = onDismiss, accent = LiminalColors.PhosphorCyan, height = 34.dp)
                }
            }
        }
    }
}

@Composable
private fun GuideLevelCard(level: LevelInfo) {
    val s = LocalAppStrings.current
    val accent = level.accentColor
    val hzColor = levelHazardColor(level)
    val shape = RoundedCornerShape(3.dp)

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(Color(0x9A131710))
            .border(0.9.dp, accent.copy(alpha = 0.4f), shape)
    ) {
        Box(
            modifier = Modifier
                .width(5.dp)
                .height(64.dp)
                .background(accent)
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(horizontal = 10.dp, vertical = 7.dp),
            verticalArrangement = Arrangement.spacedBy(3.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    modifier = Modifier.weight(1f)
                ) {
                    Text(
                        text = level.code,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 10.5.sp,
                        letterSpacing = 0.9.sp,
                        color = accent
                    )
                    Text(
                        text = "· ${level.name(s.lang)}",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 10.5.sp,
                        color = LiminalColors.BoneWhite,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                    if (level.hasOpenSky) {
                        Icon(
                            imageVector = Icons.Rounded.WbSunny,
                            contentDescription = s.openSkyBadge,
                            tint = LiminalColors.AmberPhosphor,
                            modifier = Modifier.size(11.dp)
                        )
                    }
                }
                StatusPill(level.hazard(s.lang), hzColor)
            }
            Text(
                text = level.rule(s.lang),
                fontFamily = MonoFamily,
                fontSize = 9.5.sp,
                lineHeight = 13.5.sp,
                color = LiminalColors.BoneWhite.copy(alpha = 0.88f)
            )
            if (level.entities.isEmpty()) {
                Text(
                    text = s.noEntitiesBadge,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 8.sp,
                    letterSpacing = 0.7.sp,
                    color = LiminalColors.SignalGreen
                )
            } else {
                val names = level.entities.joinToString(" · ") { id ->
                    LevelCatalog.getEntity(id).name(s.lang)
                }
                Text(
                    text = names,
                    fontFamily = MonoFamily,
                    fontSize = 8.2.sp,
                    color = if (level.entities.all { LevelCatalog.getEntity(it).isFriendly }) {
                        LiminalColors.SignalGreen
                    } else {
                        LiminalColors.BoneMuted
                    },
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
    }
}

@Composable
private fun GuideEntityCard(entity: EntityInfo) {
    val s = LocalAppStrings.current
    val accent = entity.accentColor
    val shape = RoundedCornerShape(3.dp)
    val icon = when (entity.id) {
        LevelCatalog.ENT_BACTERIA -> Icons.Rounded.Warning
        LevelCatalog.ENT_SMILER -> Icons.Rounded.Visibility
        LevelCatalog.ENT_HOUND -> Icons.Rounded.Pets
        LevelCatalog.ENT_PARTYGOER -> Icons.Rounded.Celebration
        LevelCatalog.ENT_SKIN_STEALER -> Icons.Rounded.Psychology
        else -> Icons.Rounded.Favorite
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(if (entity.isFriendly) Color(0x88112016) else Color(0x88181412))
            .border(1.dp, accent.copy(alpha = 0.45f), shape)
            .padding(10.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.Top
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(shape)
                .background(accent.copy(alpha = 0.16f))
                .border(1.dp, accent.copy(alpha = 0.55f), shape),
            contentAlignment = Alignment.Center
        ) {
            Icon(icon, contentDescription = null, tint = accent, modifier = Modifier.size(19.dp))
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Text(
                        text = entity.name(s.lang).uppercase(),
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 11.sp,
                        letterSpacing = 0.9.sp,
                        color = accent
                    )
                    if (entity.isFriendly) {
                        StatusPill(s.friendlyBadge, LiminalColors.SignalGreen)
                    }
                }
                StatusPill(entity.threat(s.lang), accent)
            }
            Text(
                text = entity.desc(s.lang),
                fontFamily = MonoFamily,
                fontSize = 9.8.sp,
                lineHeight = 14.sp,
                color = LiminalColors.BoneWhite.copy(alpha = 0.9f)
            )
            Row(
                verticalAlignment = Alignment.Top,
                horizontalArrangement = Arrangement.spacedBy(5.dp),
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(2.dp))
                    .background(Color(0x66090B08))
                    .border(0.6.dp, accent.copy(alpha = 0.3f), RoundedCornerShape(2.dp))
                    .padding(horizontal = 7.dp, vertical = 4.dp)
            ) {
                Icon(
                    imageVector = Icons.Rounded.Shield,
                    contentDescription = null,
                    tint = if (entity.isFriendly) LiminalColors.SignalGreen else LiminalColors.AmberPhosphor,
                    modifier = Modifier
                        .size(12.dp)
                        .padding(top = 1.dp)
                )
                Text(
                    text = "${s.counterplayLabel}: ${entity.counterplay(s.lang)}",
                    fontFamily = MonoFamily,
                    fontSize = 9.sp,
                    lineHeight = 12.5.sp,
                    color = if (entity.isFriendly) LiminalColors.SignalGreen else LiminalColors.AmberPhosphor
                )
            }
            Text(
                text = "${s.habitatsLabel}: ${entity.habitatCodes}",
                fontFamily = MonoFamily,
                fontSize = 8.2.sp,
                color = LiminalColors.BoneMuted
            )
        }
    }
}

@Composable
private fun GuideCard(
    icon: ImageVector,
    title: String,
    body: String,
    accent: Color
) {
    val shape = RoundedCornerShape(3.dp)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(Color(0x88161A12))
            .border(1.dp, accent.copy(alpha = 0.35f), shape)
            .padding(10.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.Top
    ) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(shape)
                .background(accent.copy(alpha = 0.14f))
                .border(1.dp, accent.copy(alpha = 0.5f), shape),
            contentAlignment = Alignment.Center
        ) {
            Icon(icon, contentDescription = null, tint = accent, modifier = Modifier.size(18.dp))
        }
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 11.sp,
                letterSpacing = 1.sp,
                color = accent
            )
            Spacer(Modifier.height(2.dp))
            Text(
                text = body,
                fontFamily = MonoFamily,
                fontSize = 10.5.sp,
                lineHeight = 15.sp,
                color = LiminalColors.BoneWhite.copy(alpha = 0.9f)
            )
        }
    }
}
