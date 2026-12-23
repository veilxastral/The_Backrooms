package com.liminal.backrooms.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

object LiminalColors {
    val ObsidianDeep = Color(0xFF0A0C09)
    val ObsidianGlass = Color(0xB80E100C)
    val ObsidianGlassStrong = Color(0xDC0E100C)
    val ObsidianPanel = Color(0xEA12150F)
    val ObsidianSoft = Color(0x99161A13)
    val AmberPhosphor = Color(0xFFE8C547)
    val AmberDim = Color(0x55E8C547)
    val AmberGlow = Color(0x2AE8C547)
    val HazardOrange = Color(0xFFE87A30)
    val HazardOrangeDim = Color(0x55E87A30)
    val PhosphorCyan = Color(0xFF6EE7F0)
    val PhosphorCyanDim = Color(0x446EE7F0)
    val EmergencyCrimson = Color(0xFFE0483A)
    val CrimsonDim = Color(0x55E0483A)
    val SignalGreen = Color(0xFF6FE08A)
    val SignalGreenDim = Color(0x446FE08A)
    val BoneWhite = Color(0xFFEDE8D8)
    val BoneMuted = Color(0xB8C7C1AD)
    val BoneFaint = Color(0x70A8A390)
    val HairlineAmber = Color(0x40E8C547)
    val HairlineSubtle = Color(0x2AEDEBDA)
    val TapePaper = Color(0xFFE6DEC8)
    val TapeInk = Color(0xFF1E1C15)
}

private val LiminalColorScheme = darkColorScheme(
    primary = LiminalColors.AmberPhosphor,
    onPrimary = LiminalColors.ObsidianDeep,
    primaryContainer = Color(0xFF332B10),
    onPrimaryContainer = LiminalColors.AmberPhosphor,
    secondary = LiminalColors.PhosphorCyan,
    onSecondary = LiminalColors.ObsidianDeep,
    tertiary = LiminalColors.HazardOrange,
    onTertiary = LiminalColors.ObsidianDeep,
    background = LiminalColors.ObsidianDeep,
    onBackground = LiminalColors.BoneWhite,
    surface = LiminalColors.ObsidianPanel,
    onSurface = LiminalColors.BoneWhite,
    surfaceVariant = Color(0xFF1C2017),
    onSurfaceVariant = LiminalColors.BoneMuted,
    error = LiminalColors.EmergencyCrimson,
    onError = Color.White,
    outline = LiminalColors.HairlineAmber
)

val MonoFamily = FontFamily.Monospace
val DisplayFamily = FontFamily.SansSerif
val TnumStyle = TextStyle(fontFeatureSettings = "tnum")

private val LiminalTypography = Typography(
    displaySmall = TextStyle(
        fontFamily = DisplayFamily,
        fontWeight = FontWeight.Black,
        fontSize = 30.sp,
        lineHeight = 32.sp,
        letterSpacing = 3.5.sp,
        color = LiminalColors.BoneWhite
    ),
    headlineSmall = TextStyle(
        fontFamily = MonoFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 18.sp,
        lineHeight = 22.sp,
        letterSpacing = 1.6.sp,
        color = LiminalColors.BoneWhite,
        fontFeatureSettings = "tnum"
    ),
    titleMedium = TextStyle(
        fontFamily = MonoFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 14.sp,
        lineHeight = 18.sp,
        letterSpacing = 1.2.sp,
        color = LiminalColors.BoneWhite,
        fontFeatureSettings = "tnum"
    ),
    bodyMedium = TextStyle(
        fontFamily = MonoFamily,
        fontWeight = FontWeight.Normal,
        fontSize = 12.sp,
        lineHeight = 17.sp,
        color = LiminalColors.BoneWhite
    ),
    bodySmall = TextStyle(
        fontFamily = MonoFamily,
        fontWeight = FontWeight.Normal,
        fontSize = 11.5.sp,
        lineHeight = 15.sp,
        letterSpacing = 0.4.sp,
        color = LiminalColors.BoneMuted,
        fontFeatureSettings = "tnum"
    ),
    labelSmall = TextStyle(
        fontFamily = MonoFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 11.sp,
        lineHeight = 13.sp,
        letterSpacing = 0.9.sp,
        color = LiminalColors.BoneMuted,
        fontFeatureSettings = "tnum"
    )
)

@Composable
fun BackroomsLiminalTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = LiminalColorScheme,
        typography = LiminalTypography,
        content = content
    )
}
