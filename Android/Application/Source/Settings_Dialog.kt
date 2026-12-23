package com.liminal.backrooms.ui

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Policy
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material3.Icon
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.AppLang
import com.liminal.backrooms.GameSettings
import com.liminal.backrooms.LocalAppStrings
import kotlin.math.roundToInt

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SettingsDialog(
    initial: GameSettings,
    onApply: (GameSettings) -> Unit,
    onDismiss: () -> Unit
) {
    val s = LocalAppStrings.current
    val context = LocalContext.current
    val openUrl: (String) -> Unit = { url ->
        try {
            val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            context.startActivity(intent)
        } catch (_: Throwable) {
            // No handler available for external link
        }
    }
    var quality by remember { mutableIntStateOf(initial.qualityLevel) }
    var vhsFx by remember { mutableStateOf(initial.vhsFxEnabled) }
    var fov by remember { mutableFloatStateOf(initial.fovDeg) }
    var touchSens by remember { mutableFloatStateOf(initial.touchSens) }
    var invertY by remember { mutableStateOf(initial.invertY) }
    var showFps by remember { mutableStateOf(initial.showFps) }
    var masterVol by remember { mutableFloatStateOf(initial.masterVol) }
    var ambienceVol by remember { mutableFloatStateOf(initial.ambienceVol) }
    var sfxVol by remember { mutableFloatStateOf(initial.sfxVol) }
    var lang by remember { mutableStateOf(initial.lang) }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0x9E050704))
            .clickable(onClick = onDismiss)
            .padding(horizontal = 24.dp, vertical = 14.dp),
        contentAlignment = Alignment.Center
    ) {
        TacticalPanel(
            modifier = Modifier
                .fillMaxWidth(0.86f)
                .clickable(enabled = false) {},
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = LiminalColors.AmberPhosphor.copy(alpha = 0.55f)
        ) {
            Column(modifier = Modifier.padding(16.dp)) {
                // Header
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(
                            imageVector = Icons.Rounded.Tune,
                            contentDescription = null,
                            tint = LiminalColors.AmberPhosphor,
                            modifier = Modifier.size(18.dp)
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = s.settingsTitle,
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 15.sp,
                            letterSpacing = 1.6.sp,
                            color = LiminalColors.BoneWhite
                        )
                    }
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Language,
                            contentDescription = null,
                            tint = LiminalColors.BoneMuted,
                            modifier = Modifier.size(15.dp)
                        )
                        TacticalChip("TR", selected = lang == AppLang.TR, onClick = { lang = AppLang.TR })
                        TacticalChip("EN", selected = lang == AppLang.EN, onClick = { lang = AppLang.EN })
                        Spacer(Modifier.width(6.dp))
                        Box(
                            modifier = Modifier
                                .size(28.dp)
                                .clip(RoundedCornerShape(3.dp))
                                .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                                .clickable(onClick = onDismiss),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(Icons.Rounded.Close, contentDescription = s.close, tint = LiminalColors.BoneMuted, modifier = Modifier.size(16.dp))
                        }
                    }
                }

                Spacer(Modifier.height(6.dp))
                HazardStripeBar(height = 3.dp)
                Spacer(Modifier.height(10.dp))

                // Two-column landscape layout for zero wasted vertical space
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f, fill = false)
                        .verticalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(18.dp)
                ) {
                    // Left column: Graphics & Controls
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        SectionLabel(Icons.Rounded.Visibility, s.setQuality)
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            val labels = listOf(s.qLow, s.qMed, s.qHigh, s.qUltra)
                            labels.forEachIndexed { idx, label ->
                                TacticalChip(
                                    text = label,
                                    selected = quality == idx,
                                    onClick = { quality = idx },
                                    modifier = Modifier.weight(1f)
                                )
                            }
                        }

                        SettingSliderRow(
                            label = s.setFov,
                            valueText = "${fov.roundToInt()}°",
                            value = fov,
                            range = 60f..95f,
                            onValueChange = { fov = it }
                        )

                        SettingSliderRow(
                            label = s.setSens,
                            valueText = "%.2fx".format(touchSens),
                            value = touchSens,
                            range = 0.35f..2.5f,
                            onValueChange = { touchSens = it }
                        )

                        SettingSwitchRow(s.setVhs, vhsFx) { vhsFx = it }
                        SettingSwitchRow(s.setInvertY, invertY) { invertY = it }
                        SettingSwitchRow(s.setShowFps, showFps) { showFps = it }
                    }

                    // Right column: Audio
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        SectionLabel(Icons.Rounded.GraphicEq, s.setMaster)
                        SettingSliderRow(
                            label = s.setMaster,
                            valueText = "${(masterVol * 100).roundToInt()}%",
                            value = masterVol,
                            range = 0f..1f,
                            accent = LiminalColors.PhosphorCyan,
                            onValueChange = { masterVol = it }
                        )
                        SettingSliderRow(
                            label = s.setAmbience,
                            valueText = "${(ambienceVol * 100).roundToInt()}%",
                            value = ambienceVol,
                            range = 0f..1f,
                            accent = LiminalColors.PhosphorCyan,
                            onValueChange = { ambienceVol = it }
                        )
                        SettingSliderRow(
                            label = s.setSfx,
                            valueText = "${(sfxVol * 100).roundToInt()}%",
                            value = sfxVol,
                            range = 0f..1f,
                            accent = LiminalColors.PhosphorCyan,
                            onValueChange = { sfxVol = it }
                        )
                        Spacer(Modifier.height(4.dp))
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(3.dp))
                                .background(Color(0x551B2016))
                                .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                                .padding(horizontal = 10.dp, vertical = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text(
                                text = s.setLanguage,
                                fontFamily = MonoFamily,
                                fontSize = 10.sp,
                                color = LiminalColors.BoneMuted
                            )
                            Text(
                                text = if (lang == AppLang.TR) "TÜRKÇE" else "ENGLISH",
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 10.sp,
                                color = LiminalColors.AmberPhosphor
                            )
                        }
                    }
                }

                Spacer(Modifier.height(10.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    SectionLabel(
                        Icons.Rounded.Policy,
                        if (lang == AppLang.TR) "YASAL & DESTEK" else "LEGAL & SUPPORT"
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        TacticalChip(
                            if (lang == AppLang.TR) "GİZLİLİK" else "PRIVACY",
                            selected = false,
                            onClick = { openUrl("https://backrooms.eaquel.blahaj.tr/privacy.html") }
                        )
                        TacticalChip(
                            if (lang == AppLang.TR) "VERİ SİLME" else "DELETE DATA",
                            selected = false,
                            onClick = { openUrl("https://backrooms.eaquel.blahaj.tr/delete-account.html") }
                        )
                        TacticalChip(
                            if (lang == AppLang.TR) "KOŞULLAR" else "TERMS",
                            selected = false,
                            onClick = { openUrl("https://backrooms.eaquel.blahaj.tr/terms.html") }
                        )
                        TacticalChip(
                            if (lang == AppLang.TR) "LİSANSLAR" else "CREDITS",
                            selected = false,
                            onClick = { openUrl("https://backrooms.eaquel.blahaj.tr/credits.html") }
                        )
                    }
                }

                Spacer(Modifier.height(12.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.End,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    TacticalButton(
                        text = s.cancel,
                        onClick = onDismiss,
                        accent = LiminalColors.BoneMuted,
                        height = 36.dp
                    )
                    Spacer(Modifier.width(10.dp))
                    TacticalButton(
                        text = s.saveSettings,
                        icon = Icons.Rounded.Check,
                        filled = true,
                        height = 36.dp,
                        onClick = {
                            onApply(
                                initial.copy(
                                    qualityLevel = quality,
                                    vhsFxEnabled = vhsFx,
                                    fovDeg = fov,
                                    touchSens = touchSens,
                                    invertY = invertY,
                                    showFps = showFps,
                                    masterVol = masterVol,
                                    ambienceVol = ambienceVol,
                                    sfxVol = sfxVol,
                                    lang = lang
                                )
                            )
                            onDismiss()
                        }
                    )
                }
            }
        }
    }
}

@Composable
private fun SectionLabel(icon: androidx.compose.ui.graphics.vector.ImageVector, text: String) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Icon(icon, contentDescription = null, tint = LiminalColors.AmberPhosphor, modifier = Modifier.size(13.dp))
        Spacer(Modifier.width(5.dp))
        Text(
            text = text,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 10.sp,
            letterSpacing = 1.1.sp,
            color = LiminalColors.AmberPhosphor
        )
    }
}

@Composable
private fun SettingSliderRow(
    label: String,
    valueText: String,
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    accent: Color = LiminalColors.AmberPhosphor,
    onValueChange: (Float) -> Unit
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(
                text = label,
                fontFamily = MonoFamily,
                fontSize = 10.sp,
                color = LiminalColors.BoneMuted
            )
            Text(
                text = valueText,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 10.sp,
                color = accent,
                style = TnumStyle
            )
        }
        Slider(
            value = value,
            onValueChange = onValueChange,
            valueRange = range,
            modifier = Modifier.height(24.dp),
            colors = SliderDefaults.colors(
                thumbColor = accent,
                activeTrackColor = accent,
                inactiveTrackColor = Color(0x44EDE8D8)
            )
        )
    }
}

@Composable
private fun SettingSwitchRow(
    label: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { onCheckedChange(!checked) }
            .padding(vertical = 1.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = label,
            fontFamily = MonoFamily,
            fontSize = 10.sp,
            color = LiminalColors.BoneWhite
        )
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = LiminalColors.ObsidianDeep,
                checkedTrackColor = LiminalColors.AmberPhosphor,
                uncheckedThumbColor = LiminalColors.BoneMuted,
                uncheckedTrackColor = Color(0x442A2E25),
                uncheckedBorderColor = LiminalColors.HairlineSubtle
            )
        )
    }
}
