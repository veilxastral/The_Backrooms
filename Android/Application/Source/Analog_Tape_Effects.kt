package com.liminal.backrooms.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.HazmatSwatch
import kotlin.math.PI
import kotlin.math.sin

/** Non-blocking CRT scanline + subtle vignette film overlay. */
@Composable
fun VhsScanlineOverlay(
    enabled: Boolean,
    modifier: Modifier = Modifier
) {
    Canvas(modifier = modifier.fillMaxSize()) {
        // Always keep gentle optical corner vignette for readable Compose HUD contrast
        drawRect(
            brush = Brush.radialGradient(
                colors = listOf(
                    Color.Transparent,
                    Color(0x28050704),
                    Color(0x7A040603)
                ),
                center = Offset(size.width * 0.5f, size.height * 0.5f),
                radius = size.maxDimension * 0.72f
            )
        )
        if (enabled) {
            val step = 4.dp.toPx().coerceAtLeast(3f)
            var y = 0f
            while (y < size.height) {
                drawLine(
                    color = Color(0x14000000),
                    start = Offset(0f, y),
                    end = Offset(size.width, y),
                    strokeWidth = 1f
                )
                y += step
            }
            // Faint warm phosphor edge bleed
            drawRect(
                color = Color(0x08E8C547),
                size = size
            )
        }
    }
}

/** Dynamic crimson & chromatic pulse driven by nearby entity danger and low sanity. */
@Composable
fun SanityDangerVignette(
    entityDanger: Float,
    sanity: Float,
    downed: Boolean,
    modifier: Modifier = Modifier
) {
    val sanityStress = ((65f - sanity) / 65f).coerceIn(0f, 1f)
    val baseIntensity = maxOf(entityDanger, sanityStress * 0.55f, if (downed) 0.85f else 0f)
    if (baseIntensity <= 0.02f) return

    val infinite = rememberInfiniteTransition(label = "dangerPulse")
    val pulse by infinite.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = if (downed) 900 else 650, easing = LinearEasing),
            repeatMode = RepeatMode.Restart
        ),
        label = "pulse"
    )
    val beat = 0.65f + 0.35f * sin(pulse * 2.0 * PI).toFloat()
    val alpha = (baseIntensity * (0.25f + 0.38f * beat)).coerceIn(0f, 0.72f)

    Canvas(modifier = modifier.fillMaxSize()) {
        val edgeColor = if (entityDanger > 0.2f || downed) {
            LiminalColors.EmergencyCrimson.copy(alpha = alpha)
        } else {
            LiminalColors.HazardOrange.copy(alpha = alpha * 0.75f)
        }
        drawRect(
            brush = Brush.radialGradient(
                colors = listOf(Color.Transparent, Color.Transparent, edgeColor),
                center = Offset(size.width * 0.5f, size.height * 0.5f),
                radius = size.maxDimension * 0.68f
            )
        )
        // Occasional glitch scanline bar when danger is high
        if (entityDanger > 0.45f && pulse > 0.82f) {
            val barY = size.height * ((pulse * 7.3f) % 1f)
            drawRect(
                color = LiminalColors.EmergencyCrimson.copy(alpha = 0.24f),
                topLeft = Offset(0f, barY),
                size = Size(size.width, 3.dp.toPx())
            )
        }
    }
}

/** Authentic MiniDV camcorder L-shaped framing ticks in all 4 screen corners. */
@Composable
fun CamcorderCornerBrackets(
    color: Color = LiminalColors.AmberPhosphor.copy(alpha = 0.48f),
    armLength: Dp = 20.dp,
    inset: Dp = 14.dp,
    strokeWidth: Dp = 1.6.dp,
    modifier: Modifier = Modifier
) {
    Canvas(modifier = modifier.fillMaxSize()) {
        val pad = inset.toPx()
        val arm = armLength.toPx()
        val sw = strokeWidth.toPx()
        val w = size.width
        val h = size.height
        // Top-Left
        drawLine(color, Offset(pad, pad), Offset(pad + arm, pad), sw, StrokeCap.Square)
        drawLine(color, Offset(pad, pad), Offset(pad, pad + arm), sw, StrokeCap.Square)
        // Top-Right
        drawLine(color, Offset(w - pad, pad), Offset(w - pad - arm, pad), sw, StrokeCap.Square)
        drawLine(color, Offset(w - pad, pad), Offset(w - pad, pad + arm), sw, StrokeCap.Square)
        // Bottom-Left
        drawLine(color, Offset(pad, h - pad), Offset(pad + arm, h - pad), sw, StrokeCap.Square)
        drawLine(color, Offset(pad, h - pad), Offset(pad, h - pad - arm), sw, StrokeCap.Square)
        // Bottom-Right
        drawLine(color, Offset(w - pad, h - pad), Offset(w - pad - arm, h - pad), sw, StrokeCap.Square)
        drawLine(color, Offset(w - pad, h - pad), Offset(w - pad, h - pad - arm), sw, StrokeCap.Square)
    }
}

/** Pulsing crimson REC ● indicator with tabular monospace timecode. */
@Composable
fun RecIndicator(
    label: String,
    timeSec: Float? = null,
    modifier: Modifier = Modifier
) {
    val infinite = rememberInfiniteTransition(label = "recBlink")
    val phase by infinite.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(1100, easing = LinearEasing)),
        label = "recPhase"
    )
    val dotAlpha = if (phase < 0.62f) 1f else 0.18f
    val sep = if (phase < 0.5f) ":" else " "
    val formatted = timeSec?.let { formatTimecode(it, sep) }

    Row(
        modifier = modifier,
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp)
    ) {
        Box(
            modifier = Modifier
                .size(8.dp)
                .clip(CircleShape)
                .background(LiminalColors.EmergencyCrimson.copy(alpha = dotAlpha))
        )
        Text(
            text = label,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 11.sp,
            letterSpacing = 1.4.sp,
            color = LiminalColors.BoneWhite
        )
        if (formatted != null) {
            Text(
                text = formatted,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Medium,
                fontSize = 11.sp,
                letterSpacing = 0.8.sp,
                color = LiminalColors.AmberPhosphor,
                style = TnumStyle
            )
        }
    }
}

fun formatTimecode(sec: Float, sep: String = ":"): String {
    val total = sec.coerceAtLeast(0f).toInt()
    val h = total / 3600
    val m = (total % 3600) / 60
    val s = total % 60
    return if (h > 0) "%02d%s%02d%s%02d".format(h, sep, m, sep, s)
    else "%02d%s%02d".format(m, sep, s)
}

/** Translucent obsidian-olive glass panel with phosphor corner ticks. */
@Composable
fun TacticalPanel(
    modifier: Modifier = Modifier,
    backgroundColor: Color = LiminalColors.ObsidianGlass,
    borderColor: Color = LiminalColors.HairlineAmber,
    cornerColor: Color = LiminalColors.AmberPhosphor,
    cornerRadius: Dp = 4.dp,
    showCorners: Boolean = true,
    content: @Composable BoxScope.() -> Unit
) {
    val shape = RoundedCornerShape(cornerRadius)
    Box(
        modifier = modifier
            .clip(shape)
            .background(backgroundColor)
            .border(BorderStroke(1.dp, borderColor), shape)
            .drawWithContent {
                drawContent()
                if (showCorners) {
                    val t = 8.dp.toPx()
                    val sw = 1.5.dp.toPx()
                    val c = cornerColor.copy(alpha = 0.78f)
                    drawLine(c, Offset(0f, 0f), Offset(t, 0f), sw)
                    drawLine(c, Offset(0f, 0f), Offset(0f, t), sw)
                    drawLine(c, Offset(size.width, 0f), Offset(size.width - t, 0f), sw)
                    drawLine(c, Offset(size.width, 0f), Offset(size.width, t), sw)
                    drawLine(c, Offset(0f, size.height), Offset(t, size.height), sw)
                    drawLine(c, Offset(0f, size.height), Offset(0f, size.height - t), sw)
                    drawLine(c, Offset(size.width, size.height), Offset(size.width - t, size.height), sw)
                    drawLine(c, Offset(size.width, size.height), Offset(size.width, size.height - t), sw)
                }
            },
        content = content
    )
}

/** Industrial caution diagonal stripe strip. */
@Composable
fun HazardStripeBar(
    color: Color = LiminalColors.AmberPhosphor,
    height: Dp = 4.dp,
    modifier: Modifier = Modifier
) {
    Canvas(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
            .clip(RoundedCornerShape(1.dp))
    ) {
        drawRect(color = color.copy(alpha = 0.14f))
        val stripeW = 8.dp.toPx()
        val gap = 14.dp.toPx()
        var x = -size.height
        while (x < size.width + size.height) {
            val path = Path().apply {
                moveTo(x, size.height)
                lineTo(x + stripeW, size.height)
                lineTo(x + stripeW + size.height, 0f)
                lineTo(x + size.height, 0f)
                close()
            }
            drawPath(path, color = color.copy(alpha = 0.58f))
            x += gap
        }
    }
}

/** Tactile monospace action button with subtle scale-on-press and haptic feedback. */
@Composable
fun TacticalButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    accent: Color = LiminalColors.AmberPhosphor,
    filled: Boolean = false,
    enabled: Boolean = true,
    height: Dp = 40.dp,
    fontSize: TextUnit = 12.sp,
    horizontalPadding: Dp = 12.dp,
    letterSpacing: TextUnit = 1.1.sp,
    iconSize: Dp = 16.dp
) {
    val haptics = LocalHapticFeedback.current
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed && enabled) 0.96f else 1f,
        animationSpec = tween(70),
        label = "btnScale"
    )
    val bg = when {
        !enabled -> Color(0x55181A16)
        filled -> if (pressed) accent.copy(alpha = 0.85f) else accent
        pressed -> accent.copy(alpha = 0.22f)
        else -> LiminalColors.ObsidianGlassStrong
    }
    val fg = when {
        !enabled -> LiminalColors.BoneFaint
        filled -> LiminalColors.ObsidianDeep
        else -> accent
    }
    val borderColor = if (enabled) accent.copy(alpha = if (filled) 0.9f else 0.58f) else LiminalColors.HairlineSubtle
    val shape = RoundedCornerShape(3.dp)

    Row(
        modifier = modifier
            .scale(scale)
            .height(height)
            .clip(shape)
            .background(bg)
            .border(1.dp, borderColor, shape)
            .clickable(
                interactionSource = interaction,
                indication = null,
                enabled = enabled
            ) {
                haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                onClick()
            }
            .padding(horizontal = horizontalPadding),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.Center
    ) {
        if (icon != null) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = fg,
                modifier = Modifier.size(iconSize)
            )
            Spacer(Modifier.width(if (iconSize < 15.dp) 4.dp else 6.dp))
        }
        Text(
            text = text,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = fontSize,
            letterSpacing = letterSpacing,
            color = fg,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}

/** Compact selectable chip for game modes, difficulties, biome locks, and presets. */
@Composable
fun TacticalChip(
    text: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    accent: Color = LiminalColors.AmberPhosphor,
    enabled: Boolean = true
) {
    val shape = RoundedCornerShape(3.dp)
    val bg = when {
        selected -> accent.copy(alpha = 0.20f)
        else -> Color(0x6612150F)
    }
    val border = when {
        selected -> accent
        else -> LiminalColors.HairlineSubtle
    }
    val fg = when {
        !enabled -> LiminalColors.BoneFaint
        selected -> accent
        else -> LiminalColors.BoneMuted
    }
    Box(
        modifier = modifier
            .clip(shape)
            .background(bg)
            .border(1.dp, border, shape)
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 9.dp, vertical = 6.dp),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text = text,
            fontFamily = MonoFamily,
            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
            fontSize = 10.sp,
            letterSpacing = 0.8.sp,
            color = fg,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}

/** 6 Hazmat visor color swatches matching proto.rs HazmatColor. */
@Composable
fun HazmatColorSwatches(
    selectedIdx: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    swatchSize: Dp = 26.dp
) {
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        HazmatSwatch.entries.forEach { swatch ->
            val selected = swatch.idx == selectedIdx
            Box(
                modifier = Modifier
                    .size(swatchSize)
                    .drawBehind {
                        if (selected) {
                            drawCircle(
                                color = swatch.accentBorder.copy(alpha = 0.35f),
                                radius = size.minDimension * 0.62f
                            )
                        }
                    }
                    .clip(RoundedCornerShape(4.dp))
                    .background(swatch.color)
                    .border(
                        width = if (selected) 2.dp else 1.dp,
                        color = if (selected) LiminalColors.BoneWhite else Color(0x55000000),
                        shape = RoundedCornerShape(4.dp)
                    )
                    .clickable { onSelect(swatch.idx) },
                contentAlignment = Alignment.Center
            ) {
                if (selected) {
                    Icon(
                        imageVector = Icons.Rounded.Check,
                        contentDescription = null,
                        tint = LiminalColors.ObsidianDeep,
                        modifier = Modifier.size(swatchSize * 0.56f)
                    )
                }
            }
        }
    }
}

/** Tiny status pill (phase, ready, online, late-join). */
@Composable
fun StatusPill(
    text: String,
    color: Color,
    modifier: Modifier = Modifier
) {
    val shape = RoundedCornerShape(2.dp)
    Box(
        modifier = modifier
            .clip(shape)
            .background(color.copy(alpha = 0.16f))
            .border(0.8.dp, color.copy(alpha = 0.65f), shape)
            .padding(horizontal = 5.dp, vertical = 2.dp)
    ) {
        Text(
            text = text,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 8.5.sp,
            letterSpacing = 0.8.sp,
            color = color,
            maxLines = 1
        )
    }
}
