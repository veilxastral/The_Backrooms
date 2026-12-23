package com.liminal.backrooms.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.EmojiEvents
import androidx.compose.material.icons.rounded.Groups
import androidx.compose.material.icons.automirrored.rounded.MenuBook
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.ShoppingBag
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material.icons.rounded.Style
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.AppLang
import com.liminal.backrooms.BiomeLockOpt
import com.liminal.backrooms.DifficultyOpt
import com.liminal.backrooms.GameModeOpt
import com.liminal.backrooms.GameSettings
import com.liminal.backrooms.HazmatSwatch
import com.liminal.backrooms.LocalAppStrings
import com.liminal.backrooms.NativeBridge
import com.liminal.backrooms.PlayerProfileState
import java.util.Locale
import kotlin.random.Random

@Composable
fun MainMenuScreen(
    settings: GameSettings,
    profile: PlayerProfileState,
    onNameChange: (String) -> Unit,
    onColorChange: (Int) -> Unit,
    onLangChange: (AppLang) -> Unit,
    onStartSolo: (mode: GameModeOpt, difficulty: DifficultyOpt, seed: Long, biomeLock: BiomeLockOpt) -> Unit,
    onOpenOnline: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenGuide: () -> Unit,
    onOpenProfileHub: (ProfileHubTab) -> Unit
) {
    val s = LocalAppStrings.current
    var showSoloSheet by remember { mutableStateOf(false) }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.horizontalGradient(
                    colors = listOf(
                        Color(0xB8090B08),
                        Color(0x40090B08),
                        Color(0x9E090B08)
                    )
                )
            )
    ) {
        CamcorderCornerBrackets()

        Column(
            modifier = Modifier
                .fillMaxSize()
                .safeDrawingPadding()
                .padding(horizontal = 28.dp, vertical = 18.dp),
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            // Top VHS Camcorder Bar
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(3.dp))
                        .background(LiminalColors.ObsidianGlassStrong)
                        .border(0.8.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                        .padding(horizontal = 9.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    RecIndicator(label = s.recLabel, timeSec = 0f)
                    Text(
                        text = "SP · 60HZ · HI-8",
                        fontFamily = MonoFamily,
                        fontSize = 10.sp,
                        letterSpacing = 1.2.sp,
                        color = LiminalColors.BoneMuted
                    )
                }
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    // Operative Level / BP Quick Pill
                    val lp = profile.levelProgress
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(3.dp))
                            .background(LiminalColors.ObsidianGlassStrong)
                            .border(1.dp, LiminalColors.AmberPhosphor.copy(alpha = 0.65f), RoundedCornerShape(3.dp))
                            .clickable { onOpenProfileHub(ProfileHubTab.PROFILE) }
                            .padding(horizontal = 9.dp, vertical = 5.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(7.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(2.dp))
                                .background(LiminalColors.AmberPhosphor)
                                .padding(horizontal = 5.dp, vertical = 1.dp)
                        ) {
                            Text(
                                text = "LV ${lp.level}",
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Black,
                                fontSize = 9.sp,
                                color = LiminalColors.ObsidianDeep,
                                style = TnumStyle
                            )
                        }
                        Icon(
                            imageVector = Icons.Rounded.Star,
                            contentDescription = null,
                            tint = LiminalColors.AmberPhosphor,
                            modifier = Modifier.size(12.dp)
                        )
                        Text(
                            text = "${profile.almondCredits} BP",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 10.sp,
                            color = LiminalColors.AmberPhosphor,
                            style = TnumStyle
                        )
                    }
                    TacticalChip(
                        text = "TR",
                        selected = settings.lang == AppLang.TR,
                        onClick = { onLangChange(AppLang.TR) }
                    )
                    TacticalChip(
                        text = "EN",
                        selected = settings.lang == AppLang.EN,
                        onClick = { onLangChange(AppLang.EN) }
                    )
                }
            }

            // Center Asymmetric Landscape Stage (leaves live 3D corridor breathing in middle)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .padding(vertical = 12.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                // Left Brand + Operative Profile Card
                Column(
                    modifier = Modifier
                        .weight(1.1f)
                        .padding(end = 24.dp),
                    verticalArrangement = Arrangement.Center
                ) {
                    Text(
                        text = "ASYNC // ARCHIVE TAPE 04",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 10.sp,
                        letterSpacing = 2.2.sp,
                        color = LiminalColors.AmberPhosphor
                    )
                    Spacer(Modifier.height(4.dp))
                    Text(
                        text = "BACKROOMS",
                        fontFamily = DisplayFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 38.sp,
                        letterSpacing = 5.sp,
                        lineHeight = 38.sp,
                        color = LiminalColors.BoneWhite
                    )
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Text(
                            text = "// LIMINAL",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 20.sp,
                            letterSpacing = 4.sp,
                            color = LiminalColors.AmberPhosphor
                        )
                        StatusPill(
                            if (settings.lang == AppLang.EN) "25 MAPS · CO-OP 1–8" else "25 HARİTA · EŞLİ 1–8",
                            LiminalColors.PhosphorCyan
                        )
                    }
                    Spacer(Modifier.height(6.dp))
                    HazardStripeBar(modifier = Modifier.fillMaxWidth(0.76f), height = 3.dp)
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = s.subtitle,
                        fontFamily = MonoFamily,
                        fontSize = 10.sp,
                        letterSpacing = 1.1.sp,
                        color = LiminalColors.BoneMuted
                    )

                    Spacer(Modifier.height(16.dp))

                    // Operative Callsign + Hazmat Visor Selector
                    TacticalPanel(
                        modifier = Modifier.fillMaxWidth(0.88f),
                        backgroundColor = LiminalColors.ObsidianGlass
                    ) {
                        Column(
                            modifier = Modifier.padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(34.dp)
                                        .clip(RoundedCornerShape(3.dp))
                                        .background(HazmatSwatch.fromIdx(settings.colorIdx).color.copy(alpha = 0.22f))
                                        .border(
                                            1.dp,
                                            HazmatSwatch.fromIdx(settings.colorIdx).color,
                                            RoundedCornerShape(3.dp)
                                        ),
                                    contentAlignment = Alignment.Center
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Person,
                                        contentDescription = null,
                                        tint = HazmatSwatch.fromIdx(settings.colorIdx).color,
                                        modifier = Modifier.size(18.dp)
                                    )
                                }
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = s.callsignLabel,
                                        fontFamily = MonoFamily,
                                        fontSize = 9.sp,
                                        letterSpacing = 1.2.sp,
                                        color = LiminalColors.BoneMuted
                                    )
                                    BasicTextField(
                                        value = settings.playerName,
                                        onValueChange = { onNameChange(it.take(16)) },
                                        singleLine = true,
                                        cursorBrush = SolidColor(LiminalColors.AmberPhosphor),
                                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                                        textStyle = TextStyle(
                                            fontFamily = MonoFamily,
                                            fontWeight = FontWeight.Bold,
                                            fontSize = 13.sp,
                                            letterSpacing = 1.sp,
                                            color = LiminalColors.BoneWhite
                                        ),
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(top = 2.dp)
                                    )
                                }
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(
                                    text = "${s.visorLabel}: ${s.colorNames.getOrElse(settings.colorIdx) { "" }.uppercase(if (settings.lang == AppLang.TR) Locale.forLanguageTag("tr-TR") else Locale.ROOT)}",
                                    fontFamily = MonoFamily,
                                    fontSize = 8.5.sp,
                                    letterSpacing = 0.8.sp,
                                    color = LiminalColors.BoneMuted,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                            HazmatColorSwatches(
                                selectedIdx = settings.colorIdx,
                                onSelect = onColorChange,
                                swatchSize = 26.dp
                            )
                        }
                    }
                }

                // Right Action Deck
                Column(
                    modifier = Modifier.width(376.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    MenuActionCard(
                        title = s.soloTitle,
                        subtitle = s.soloDesc,
                        icon = Icons.Rounded.PlayArrow,
                        accent = LiminalColors.AmberPhosphor,
                        primary = true,
                        onClick = { showSoloSheet = true }
                    )
                    MenuActionCard(
                        title = s.onlineTitle,
                        subtitle = s.onlineDesc,
                        icon = Icons.Rounded.Groups,
                        accent = LiminalColors.PhosphorCyan,
                        primary = false,
                        onClick = onOpenOnline
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        TacticalButton(
                            text = s.settingsTitle,
                            icon = Icons.Rounded.Settings,
                            accent = LiminalColors.BoneWhite,
                            height = 42.dp,
                            modifier = Modifier.weight(1f),
                            onClick = onOpenSettings
                        )
                        TacticalButton(
                            text = s.guideTitle,
                            icon = Icons.AutoMirrored.Rounded.MenuBook,
                            accent = LiminalColors.HazardOrange,
                            height = 42.dp,
                            modifier = Modifier.weight(1f),
                            onClick = onOpenGuide
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        TacticalButton(
                            text = s.tabShop,
                            icon = Icons.Rounded.ShoppingBag,
                            accent = LiminalColors.AmberPhosphor,
                            height = 40.dp,
                            fontSize = 10.5.sp,
                            horizontalPadding = 8.dp,
                            letterSpacing = 0.6.sp,
                            iconSize = 14.dp,
                            modifier = Modifier.weight(0.92f),
                            onClick = { onOpenProfileHub(ProfileHubTab.SHOP) }
                        )
                        TacticalButton(
                            text = s.tabWardrobe,
                            icon = Icons.Rounded.Style,
                            accent = LiminalColors.SignalGreen,
                            height = 40.dp,
                            fontSize = 10.5.sp,
                            horizontalPadding = 8.dp,
                            letterSpacing = 0.6.sp,
                            iconSize = 14.dp,
                            modifier = Modifier.weight(1.0f),
                            onClick = { onOpenProfileHub(ProfileHubTab.WARDROBE) }
                        )
                        TacticalButton(
                            text = s.tabBattlePass,
                            icon = Icons.Rounded.EmojiEvents,
                            accent = LiminalColors.PhosphorCyan,
                            height = 40.dp,
                            fontSize = 10.5.sp,
                            horizontalPadding = 8.dp,
                            letterSpacing = 0.6.sp,
                            iconSize = 14.dp,
                            modifier = Modifier.weight(1.32f),
                            onClick = { onOpenProfileHub(ProfileHubTab.BATTLE_PASS) }
                        )
                    }
                }
            }

            // Footer Telemetry Strip
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(2.dp))
                        .background(LiminalColors.ObsidianGlass)
                        .border(0.8.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(2.dp))
                        .padding(horizontal = 8.dp, vertical = 4.dp)
                ) {
                    Text(
                        text = s.footerTelemetry,
                        fontFamily = MonoFamily,
                        fontSize = 9.sp,
                        letterSpacing = 1.sp,
                        color = LiminalColors.BoneMuted
                    )
                }
                if (!NativeBridge.isLoaded) {
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(2.dp))
                            .background(LiminalColors.HazardOrange.copy(alpha = 0.16f))
                            .border(0.8.dp, LiminalColors.HazardOrange.copy(alpha = 0.6f), RoundedCornerShape(2.dp))
                            .padding(horizontal = 8.dp, vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(5.dp)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Warning,
                            contentDescription = null,
                            tint = LiminalColors.HazardOrange,
                            modifier = Modifier.size(12.dp)
                        )
                        Text(
                            text = s.nativeMissingWarn,
                            fontFamily = MonoFamily,
                            fontSize = 9.sp,
                            color = LiminalColors.HazardOrange
                        )
                    }
                }
            }
        }

        AnimatedVisibility(
            visible = showSoloSheet,
            enter = fadeIn(),
            exit = fadeOut()
        ) {
            SoloConfigDialog(
                onDismiss = { showSoloSheet = false },
                onStart = { mode, diff, seed, biome ->
                    showSoloSheet = false
                    onStartSolo(mode, diff, seed, biome)
                }
            )
        }
    }
}

@Composable
private fun MenuActionCard(
    title: String,
    subtitle: String,
    icon: ImageVector,
    accent: Color,
    primary: Boolean,
    onClick: () -> Unit
) {
    val bg = if (primary) {
        Brush.horizontalGradient(
            listOf(accent.copy(alpha = 0.24f), LiminalColors.ObsidianGlassStrong)
        )
    } else {
        Brush.horizontalGradient(
            listOf(LiminalColors.ObsidianGlassStrong, LiminalColors.ObsidianGlass)
        )
    }
    val shape = RoundedCornerShape(4.dp)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(64.dp)
            .clip(shape)
            .background(bg)
            .border(1.dp, accent.copy(alpha = if (primary) 0.85f else 0.45f), shape)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(RoundedCornerShape(3.dp))
                .background(if (primary) accent else accent.copy(alpha = 0.16f))
                .border(1.dp, accent.copy(alpha = 0.7f), RoundedCornerShape(3.dp)),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = if (primary) LiminalColors.ObsidianDeep else accent,
                modifier = Modifier.size(22.dp)
            )
        }
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 14.sp,
                letterSpacing = 1.4.sp,
                color = if (primary) LiminalColors.AmberPhosphor else LiminalColors.BoneWhite
            )
            Text(
                text = subtitle,
                fontFamily = MonoFamily,
                fontSize = 9.5.sp,
                color = LiminalColors.BoneMuted,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
        Icon(
            imageVector = Icons.Rounded.ChevronRight,
            contentDescription = null,
            tint = accent.copy(alpha = 0.85f),
            modifier = Modifier.size(20.dp)
        )
    }
}

@Composable
private fun SoloConfigDialog(
    onDismiss: () -> Unit,
    onStart: (GameModeOpt, DifficultyOpt, Long, BiomeLockOpt) -> Unit
) {
    val s = LocalAppStrings.current
    var mode by remember { mutableStateOf(GameModeOpt.ESCAPE_FUSES) }
    var diff by remember { mutableStateOf(DifficultyOpt.NORMAL) }
    var biome by remember { mutableStateOf(BiomeLockOpt.AUTO) }
    var seed by remember { mutableLongStateOf(4815162342L) }
    var seedText by remember { mutableStateOf("4815162342") }
    var showLevelPicker by remember { mutableStateOf(false) }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xA6050704))
            .clickable(onClick = onDismiss)
            .safeDrawingPadding()
            .padding(horizontal = 20.dp, vertical = 10.dp),
        contentAlignment = Alignment.Center
    ) {
        TacticalPanel(
            modifier = Modifier
                .width(560.dp)
                .fillMaxHeight(0.94f)
                .clickable(enabled = false) {},
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = LiminalColors.AmberPhosphor.copy(alpha = 0.7f)
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(7.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = s.soloTitle,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 15.sp,
                        letterSpacing = 1.6.sp,
                        color = LiminalColors.AmberPhosphor
                    )
                    Box(
                        modifier = Modifier
                            .size(34.dp)
                            .clip(RoundedCornerShape(3.dp))
                            .clickable(onClick = onDismiss),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = s.close,
                            tint = LiminalColors.BoneMuted,
                            modifier = Modifier.size(20.dp)
                        )
                    }
                }
                HazardStripeBar(height = 2.dp)

                // Scrollable options body so the Launch footer always stays visible on landscape phones
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    // Mode
                    Text(s.modeLabel, fontFamily = MonoFamily, fontSize = 9.5.sp, color = LiminalColors.BoneMuted)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TacticalChip(s.modeEscape, selected = mode == GameModeOpt.ESCAPE_FUSES, onClick = { mode = GameModeOpt.ESCAPE_FUSES }, modifier = Modifier.weight(1f))
                        TacticalChip(s.modeEndless, selected = mode == GameModeOpt.ENDLESS, onClick = { mode = GameModeOpt.ENDLESS }, modifier = Modifier.weight(1f))
                    }

                    // Difficulty
                    Text(s.difficultyLabel, fontFamily = MonoFamily, fontSize = 9.5.sp, color = LiminalColors.BoneMuted)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TacticalChip(s.diffExplorer, selected = diff == DifficultyOpt.EXPLORER, onClick = { diff = DifficultyOpt.EXPLORER }, accent = LiminalColors.PhosphorCyan, modifier = Modifier.weight(1f))
                        TacticalChip(s.diffNormal, selected = diff == DifficultyOpt.NORMAL, onClick = { diff = DifficultyOpt.NORMAL }, accent = LiminalColors.AmberPhosphor, modifier = Modifier.weight(1f))
                        TacticalChip(s.diffNightmare, selected = diff == DifficultyOpt.NIGHTMARE, onClick = { diff = DifficultyOpt.NIGHTMARE }, accent = LiminalColors.EmergencyCrimson, modifier = Modifier.weight(1f))
                    }

                    // 25 Canonical Levels Selector (with full rule preview!)
                    Text(s.biomeLabel, fontFamily = MonoFamily, fontSize = 9.5.sp, color = LiminalColors.BoneMuted)
                    LevelSelectorButton(
                        selected = biome,
                        onClick = { showLevelPicker = true }
                    )

                    // Seed
                    Text(s.seedLabel, fontFamily = MonoFamily, fontSize = 9.5.sp, color = LiminalColors.BoneMuted)
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .height(32.dp)
                                .clip(RoundedCornerShape(3.dp))
                                .background(Color(0x880B0D09))
                                .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                                .padding(horizontal = 10.dp),
                            contentAlignment = Alignment.CenterStart
                        ) {
                            BasicTextField(
                                value = seedText,
                                onValueChange = { raw ->
                                    val filtered = raw.filter { it.isDigit() }.take(14)
                                    seedText = filtered
                                    seed = filtered.toLongOrNull()?.coerceAtLeast(1L) ?: 1L
                                },
                                singleLine = true,
                                cursorBrush = SolidColor(LiminalColors.AmberPhosphor),
                                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                                textStyle = TextStyle(
                                    fontFamily = MonoFamily,
                                    fontSize = 12.sp,
                                    color = LiminalColors.BoneWhite,
                                    fontFeatureSettings = "tnum"
                                ),
                                modifier = Modifier.fillMaxWidth()
                            )
                        }
                        TacticalButton(
                            text = s.randomSeed,
                            icon = Icons.Rounded.Shuffle,
                            height = 32.dp,
                            onClick = {
                                val next = Random.nextLong(100_000L, 9_999_999_999L)
                                seed = next
                                seedText = next.toString()
                            }
                        )
                    }
                }

                // Sticky Launch Footer
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.End
                ) {
                    TacticalButton(text = s.cancel, onClick = onDismiss, accent = LiminalColors.BoneMuted, height = 36.dp)
                    Spacer(Modifier.width(10.dp))
                    TacticalButton(
                        text = s.launchNow,
                        icon = Icons.Rounded.PlayArrow,
                        filled = true,
                        height = 36.dp,
                        onClick = { onStart(mode, diff, seed, biome) }
                    )
                }
            }
        }

        AnimatedVisibility(
            visible = showLevelPicker,
            enter = fadeIn(),
            exit = fadeOut()
        ) {
            LevelPickerModal(
                selected = biome,
                onSelect = { biome = it },
                onDismiss = { showLevelPicker = false }
            )
        }
    }
}
