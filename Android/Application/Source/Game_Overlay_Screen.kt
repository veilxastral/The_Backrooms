package com.liminal.backrooms.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Chat
import androidx.compose.material.icons.automirrored.rounded.DirectionsRun
import androidx.compose.material.icons.automirrored.rounded.ExitToApp
import androidx.compose.material.icons.automirrored.rounded.Send
import androidx.compose.material.icons.rounded.AccessibilityNew
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Description
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.FlashlightOff
import androidx.compose.material.icons.rounded.FlashlightOn
import androidx.compose.material.icons.rounded.Groups
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.LocationOn
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radar
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.TouchApp
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material.icons.rounded.WaterDrop
import androidx.compose.material.icons.rounded.WbIncandescent
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.AppLang
import com.liminal.backrooms.ChatEntryModel
import com.liminal.backrooms.EngineState
import com.liminal.backrooms.GameSettings
import com.liminal.backrooms.HudMarker
import com.liminal.backrooms.LevelCatalog
import com.liminal.backrooms.LevelInfo
import com.liminal.backrooms.LocalAppStrings
import com.liminal.backrooms.LoreCatalog
import com.liminal.backrooms.NativeBridge
import com.liminal.backrooms.ProtocolCodec
import com.liminal.backrooms.RunStatsModel
import kotlinx.coroutines.delay
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin

@Composable
fun GameHudScreen(
    engine: EngineState,
    settings: GameSettings,
    onOpenSettings: () -> Unit,
    onReturnToLobby: () -> Unit,
    onReturnToMenu: () -> Unit,
    onSendClientJson: (String) -> Unit
) {
    val s = LocalAppStrings.current
    val haptics = LocalHapticFeedback.current
    val hud = engine.hud
    val isOnlineRoom = engine.room != null

    var moveX by remember { mutableFloatStateOf(0f) }
    var moveZ by remember { mutableFloatStateOf(0f) }
    var sprintActive by remember { mutableStateOf(false) }
    var crouchActive by remember { mutableStateOf(false) }
    var interactHeld by remember { mutableStateOf(false) }
    var paused by remember { mutableStateOf(false) }
    var showPingBar by remember { mutableStateOf(false) }
    var showRadar by remember { mutableStateOf(true) }
    var showChat by remember { mutableStateOf(false) }
    var chatDraft by remember { mutableStateOf("") }
    var dismissedNoteId by remember { mutableIntStateOf(-1) }
    var showArrivalBanner by remember { mutableStateOf(false) }
    var arrivalBiomeId by remember { mutableIntStateOf(hud.biome) }
    var prevBiomeId by remember { mutableIntStateOf(hud.biome) }
    val localTransitionPulse = remember { Animatable(0f) }
    val currentLevel = remember(hud.biome) { LevelCatalog.get(hud.biome) }
    val arrivalLevel = remember(arrivalBiomeId) { LevelCatalog.get(arrivalBiomeId) }

    // Show sleek 6-second Level Arrival & Survival Rule banner + VHS noclip dip whenever biome changes
    LaunchedEffect(hud.biome) {
        if (hud.biome != prevBiomeId) {
            prevBiomeId = hud.biome
            localTransitionPulse.snapTo(1f)
            localTransitionPulse.animateTo(0f, animationSpec = tween(durationMillis = 820))
        }
        arrivalBiomeId = hud.biome
        showArrivalBanner = true
        delay(6000L)
        showArrivalBanner = false
    }

    // Reset dismissed note once engine clears or switches to a different note
    LaunchedEffect(hud.activeNoteId) {
        if (hud.activeNoteId < 0) dismissedNoteId = -1
    }
    val activeNoteVisible = hud.activeNoteId >= 0 && hud.activeNoteId != dismissedNoteId

    // Push continuous movement state whenever any input changes (and zero cleanly on pause/modal/dispose)
    LaunchedEffect(moveX, moveZ, sprintActive, crouchActive, interactHeld, paused, activeNoteVisible, showChat) {
        if (paused || activeNoteVisible || showChat) {
            NativeBridge.safeSetMoveInput(0f, 0f, false, crouchActive, false)
        } else {
            NativeBridge.safeSetMoveInput(moveX, moveZ, sprintActive, crouchActive, interactHeld)
        }
    }

    Box(modifier = Modifier.fillMaxSize()) {
        // Layer 1: Full-screen Multi-touch Camera Look Pad (behind controls)
        if (!paused && !activeNoteVisible) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .pointerInput(settings.touchSens, settings.invertY) {
                        val baseRadPerPx = 0.0042f * settings.touchSens
                        val pitchSign = if (settings.invertY) 1f else -1f
                        awaitEachGesture {
                            val down = awaitFirstDown(requireUnconsumed = false)
                            val activeId = down.id
                            while (true) {
                                val event = awaitPointerEvent(PointerEventPass.Main)
                                val change = event.changes.firstOrNull { it.id == activeId } ?: break
                                if (!change.pressed) break
                                val delta = change.positionChange()
                                if (delta != Offset.Zero) {
                                    NativeBridge.safeAddLookDelta(
                                        deltaYawRad = delta.x * baseRadPerPx,
                                        deltaPitchRad = delta.y * pitchSign * baseRadPerPx
                                    )
                                    change.consume()
                                }
                            }
                        }
                    }
            )
        }

        // Layer 2: Dynamic Sanity & Entity Danger Screen FX
        SanityDangerVignette(
            entityDanger = hud.entityDanger,
            sanity = hud.sanity,
            downed = hud.downed
        )

        // Subtle framing ticks
        CamcorderCornerBrackets(
            color = if (hud.entityDanger > 0.35f) LiminalColors.EmergencyCrimson.copy(alpha = 0.6f)
            else LiminalColors.AmberPhosphor.copy(alpha = 0.32f),
            armLength = 16.dp,
            inset = 10.dp
        )

        // Layer 3: Subtle Center Crosshair
        if (!paused && !activeNoteVisible && !hud.downed) {
            Box(
                modifier = Modifier
                    .align(Alignment.Center)
                    .size(if (hud.interactHint.isNotBlank()) 8.dp else 4.dp)
                    .clip(CircleShape)
                    .background(
                        if (hud.interactHint.isNotBlank()) LiminalColors.AmberPhosphor
                        else LiminalColors.BoneWhite.copy(alpha = 0.55f)
                    )
                    .border(
                        width = if (hud.interactHint.isNotBlank()) 1.dp else 0.dp,
                        color = Color.Black.copy(alpha = 0.5f),
                        shape = CircleShape
                    )
            )
        }

        // Layer 4: Contextual Interact Prompt Banner above bottom center
        if (hud.interactHint.isNotBlank() && !paused && !activeNoteVisible) {
            Box(
                modifier = Modifier
                    .align(Alignment.Center)
                    .padding(top = 66.dp)
                    .clip(RoundedCornerShape(3.dp))
                    .background(LiminalColors.ObsidianGlassStrong)
                    .border(1.dp, LiminalColors.AmberPhosphor, RoundedCornerShape(3.dp))
                    .padding(horizontal = 12.dp, vertical = 5.dp)
            ) {
                Text(
                    text = "[ ${s.btnInteract} ] ${hud.interactHint}",
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 11.sp,
                    letterSpacing = 0.9.sp,
                    color = LiminalColors.AmberPhosphor
                )
            }
        }

        // Layer 5: Top Camcorder HUD Bar + Vitals + Compass + Radar
        Box(
            modifier = Modifier
                .fillMaxSize()
                .safeDrawingPadding()
                .padding(horizontal = 14.dp, vertical = 10.dp)
        ) {
            // Top-Left: REC + Timecode + Biome + Coords + Slender Vitals
            Column(
                modifier = Modifier.align(Alignment.TopStart),
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    modifier = Modifier
                        .clip(RoundedCornerShape(3.dp))
                        .background(Color(0x8A0B0D09))
                        .border(0.7.dp, currentLevel.accentColor.copy(alpha = 0.45f), RoundedCornerShape(3.dp))
                        .padding(horizontal = 8.dp, vertical = 4.dp)
                ) {
                    RecIndicator(label = s.recLabel, timeSec = hud.timeSec)
                    Box(
                        modifier = Modifier
                            .size(5.dp)
                            .clip(RoundedCornerShape(1.dp))
                            .background(currentLevel.accentColor)
                    )
                    Text(
                        text = "${currentLevel.code} · ${currentLevel.name(settings.lang)}",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 9.5.sp,
                        letterSpacing = 0.6.sp,
                        color = currentLevel.accentColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.widthIn(max = 175.dp)
                    )
                }
                Text(
                    text = "(%d, %d) · %.0fm · C[%d,%d]".format(
                        hud.x.toInt(), hud.z.toInt(), hud.distanceM, hud.chunkX, hud.chunkZ
                    ),
                    fontFamily = MonoFamily,
                    fontSize = 8.5.sp,
                    color = LiminalColors.BoneMuted,
                    style = TnumStyle
                )
                Spacer(Modifier.height(2.dp))
                // Slender crisp vital bars (no bulky boxed cards!)
                Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                    VitalSlimBar(s.vitalHp, hud.health / 100f, if (hud.health < 35f) LiminalColors.EmergencyCrimson else LiminalColors.SignalGreen)
                    VitalSlimBar(s.vitalStm, hud.stamina / 100f, LiminalColors.AmberPhosphor)
                    VitalSlimBar(s.vitalSan, hud.sanity / 100f, if (hud.sanity < 40f) LiminalColors.HazardOrange else LiminalColors.PhosphorCyan)
                    VitalSlimBar(s.vitalBat, hud.battery / 100f, if (hud.battery < 20f) LiminalColors.EmergencyCrimson else Color(0xFFFFEE96))
                }
                // Compact animated posture indicator (Standing / Crouched / Airborne)
                val postureState = when {
                    hud.airborne -> 2
                    hud.crouching || hud.crouchBlend > 0.35f -> 1
                    else -> 0
                }
                val postureColor by animateColorAsState(
                    targetValue = when (postureState) {
                        2 -> LiminalColors.PhosphorCyan
                        1 -> LiminalColors.AmberPhosphor
                        else -> LiminalColors.BoneMuted
                    },
                    animationSpec = tween(180),
                    label = "postureColor"
                )
                AnimatedContent(
                    targetState = postureState,
                    transitionSpec = {
                        (fadeIn(tween(150)) + slideInVertically { it / 2 }) togetherWith
                            (fadeOut(tween(120)) + slideOutVertically { -it / 2 })
                    },
                    label = "postureBadge"
                ) { st ->
                    val label = when (st) {
                        2 -> s.postureAir
                        1 -> s.postureCrouch
                        else -> s.postureStand
                    }
                    Row(
                        modifier = Modifier
                            .padding(top = 2.dp)
                            .clip(RoundedCornerShape(2.dp))
                            .background(Color(0x780B0D09))
                            .border(0.6.dp, postureColor.copy(alpha = 0.50f), RoundedCornerShape(2.dp))
                            .padding(horizontal = 6.dp, vertical = 2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(3.dp)
                    ) {
                        Icon(
                            imageVector = when (st) {
                                2 -> Icons.Rounded.ArrowUpward
                                1 -> Icons.Rounded.KeyboardArrowDown
                                else -> Icons.Rounded.AccessibilityNew
                            },
                            contentDescription = null,
                            tint = postureColor,
                            modifier = Modifier.size(10.dp)
                        )
                        Text(
                            text = label,
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 7.5.sp,
                            letterSpacing = 0.6.sp,
                            color = postureColor
                        )
                    }
                }
            }

            // Top-Center: Horizontal Compass Strip + Exit Open Banner + Level Arrival Toast
            Column(
                modifier = Modifier.align(Alignment.TopCenter),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(5.dp)
            ) {
                CompassStrip(
                    yawRad = hud.yaw,
                    markers = hud.markers,
                    modifier = Modifier.width(248.dp)
                )
                if (hud.exitOpen) {
                    StatusPill(s.exitOpenBanner, LiminalColors.SignalGreen)
                }
                AnimatedVisibility(
                    visible = showArrivalBanner && !paused && !activeNoteVisible,
                    enter = slideInVertically(initialOffsetY = { -it / 2 }) + fadeIn(tween(260)),
                    exit = slideOutVertically(targetOffsetY = { -it / 2 }) + fadeOut(tween(340))
                ) {
                    LevelArrivalBanner(
                        level = arrivalLevel,
                        lang = settings.lang,
                        onDismiss = { showArrivalBanner = false }
                    )
                }
            }

            // Top-Right: Telemetry chips (Ping, FPS, Fuses) + Chat + Pause + Collapsible Radar
            Column(
                modifier = Modifier.align(Alignment.TopEnd),
                horizontalAlignment = Alignment.End,
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp)
                ) {
                    // Fuse / Escape Counter
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(3.dp))
                            .background(Color(0x9A0B0D09))
                            .border(
                                0.8.dp,
                                if (hud.exitOpen) LiminalColors.SignalGreen else LiminalColors.AmberDim,
                                RoundedCornerShape(3.dp)
                            )
                            .padding(horizontal = 7.dp, vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Bolt,
                            contentDescription = null,
                            tint = if (hud.exitOpen) LiminalColors.SignalGreen else LiminalColors.AmberPhosphor,
                            modifier = Modifier.size(12.dp)
                        )
                        Text(
                            text = "${hud.fusesActive}/${hud.fusesRequired}",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 10.sp,
                            color = if (hud.exitOpen) LiminalColors.SignalGreen else LiminalColors.BoneWhite,
                            style = TnumStyle
                        )
                    }
                    if (engine.connected) {
                        TelemetryChip("${engine.rttMs}ms", LiminalColors.PhosphorCyan)
                    }
                    if (settings.showFps) {
                        TelemetryChip("${engine.fps} FPS", LiminalColors.BoneMuted)
                    }
                    HudMiniIconButton(Icons.Rounded.Radar, active = showRadar, accent = LiminalColors.AmberPhosphor) {
                        showRadar = !showRadar
                    }
                    if (isOnlineRoom) {
                        HudMiniIconButton(Icons.AutoMirrored.Rounded.Chat, active = showChat, accent = LiminalColors.PhosphorCyan) {
                            showChat = !showChat
                        }
                    }
                    HudMiniIconButton(Icons.Rounded.Pause, active = paused, accent = LiminalColors.BoneWhite) {
                        paused = true
                    }
                }

                // Collapsible circular VHS Radar Minimap
                AnimatedVisibility(visible = showRadar) {
                    VhsRadarMinimap(
                        yawRad = hud.yaw,
                        markers = hud.markers,
                        entityDanger = hud.entityDanger,
                        size = 86.dp
                    )
                }
            }

            // Bottom-Left: Virtual Analog Joystick
            if (!paused && !activeNoteVisible) {
                VirtualJoystick(
                    modifier = Modifier
                        .align(Alignment.BottomStart)
                        .padding(start = 10.dp, bottom = 8.dp),
                    size = 128.dp,
                    onVectorChanged = { x, z ->
                        moveX = x
                        moveZ = z
                    }
                )
            }

            // Bottom-Right: Ergonomic Action Cluster
            if (!paused && !activeNoteVisible) {
                Column(
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .padding(end = 4.dp, bottom = 4.dp),
                    horizontalAlignment = Alignment.End,
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    // Quick-Ping Radial Bar when toggled
                    AnimatedVisibility(visible = showPingBar) {
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(5.dp),
                            modifier = Modifier
                                .clip(RoundedCornerShape(4.dp))
                                .background(LiminalColors.ObsidianGlassStrong)
                                .border(1.dp, LiminalColors.HairlineAmber, RoundedCornerShape(4.dp))
                                .padding(horizontal = 6.dp, vertical = 5.dp)
                        ) {
                            PingActionChip(s.pingDanger, LiminalColors.EmergencyCrimson) {
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_PING_DANGER)
                                showPingBar = false
                            }
                            PingActionChip(s.pingItem, LiminalColors.PhosphorCyan) {
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_PING_ITEM)
                                showPingBar = false
                            }
                            PingActionChip(s.pingHere, LiminalColors.AmberPhosphor) {
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_PING_HERE)
                                showPingBar = false
                            }
                            PingActionChip(s.pingGroup, LiminalColors.BoneWhite) {
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_PING_GROUP_UP)
                                showPingBar = false
                            }
                            PingActionChip(s.pingExit, LiminalColors.SignalGreen) {
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_PING_EXIT)
                                showPingBar = false
                            }
                        }
                    }

                    // Upper utility row: Ping, Almond Water, Flare, Jump
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        HudCircleButton(
                            icon = Icons.Rounded.Flag,
                            label = s.btnPing,
                            accent = if (showPingBar) LiminalColors.AmberPhosphor else LiminalColors.BoneWhite,
                            active = showPingBar,
                            size = 44.dp,
                            onClick = { showPingBar = !showPingBar }
                        )
                        HudCircleButton(
                            icon = Icons.Rounded.WaterDrop,
                            label = s.btnAlmond,
                            badge = hud.almondWaters.toString(),
                            accent = LiminalColors.PhosphorCyan,
                            enabled = hud.almondWaters > 0,
                            size = 46.dp,
                            onClick = {
                                haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_USE_ALMOND)
                            }
                        )
                        HudCircleButton(
                            icon = Icons.Rounded.WbIncandescent,
                            label = s.btnFlare,
                            badge = hud.glowsticks.toString(),
                            accent = LiminalColors.SignalGreen,
                            enabled = hud.glowsticks > 0,
                            size = 46.dp,
                            onClick = {
                                haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_DROP_FLARE)
                            }
                        )
                        HudCircleButton(
                            icon = Icons.Rounded.ArrowUpward,
                            label = s.btnJump,
                            accent = LiminalColors.PhosphorCyan,
                            active = hud.airborne,
                            enabled = !hud.downed,
                            size = 52.dp,
                            onClick = {
                                haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                                if (crouchActive) {
                                    crouchActive = false
                                }
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_JUMP)
                            }
                        )
                    }

                    // Lower primary thumb row: Crouch/Stand, Flashlight (with battery ring!), Sprint, Interact
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        HudCircleButton(
                            icon = if (crouchActive) Icons.Rounded.KeyboardArrowDown else Icons.Rounded.AccessibilityNew,
                            label = if (crouchActive) s.btnStand else s.btnCrouch,
                            accent = if (crouchActive) LiminalColors.AmberPhosphor else LiminalColors.BoneWhite,
                            active = crouchActive,
                            size = 50.dp,
                            onClick = {
                                haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                crouchActive = !crouchActive
                                if (crouchActive) sprintActive = false
                            }
                        )
                        // Flashlight button with circular battery ring!
                        FlashlightRingButton(
                            on = hud.flashlightOn,
                            batteryPct = hud.battery / 100f,
                            label = s.btnLight,
                            onClick = {
                                haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                NativeBridge.safeTriggerAction(NativeBridge.ACTION_TOGGLE_FLASHLIGHT)
                            }
                        )
                        // Sprint toggle (amber glow when active)
                        HudCircleButton(
                            icon = Icons.AutoMirrored.Rounded.DirectionsRun,
                            label = s.btnSprint,
                            accent = LiminalColors.AmberPhosphor,
                            active = sprintActive,
                            size = 58.dp,
                            onClick = {
                                sprintActive = !sprintActive
                                if (sprintActive) crouchActive = false
                            }
                        )
                        // Hold-to-Interact button (highlights vividly when interactHint is active!)
                        HoldInteractButton(
                            highlighted = hud.interactHint.isNotBlank(),
                            label = s.btnInteract,
                            onHeldChanged = { interactHeld = it }
                        )
                    }
                }
            }

            // Optional In-Game Quick Chat Drawer
            AnimatedVisibility(
                visible = showChat && isOnlineRoom && !paused,
                modifier = Modifier
                    .align(Alignment.CenterStart)
                    .padding(top = 48.dp)
            ) {
                InGameChatPanel(
                    messages = engine.chatFeed.ifEmpty { engine.room?.recentChat.orEmpty() },
                    draft = chatDraft,
                    onDraftChange = { chatDraft = it.take(180) },
                    onSend = {
                        if (chatDraft.isNotBlank()) {
                            onSendClientJson(ProtocolCodec.chat(chatDraft))
                            chatDraft = ""
                        }
                    },
                    onClose = { showChat = false }
                )
            }
        }

        // Layer 6: Downed / Revive Overlay
        if (hud.downed && !paused) {
            DownedOverlay(
                title = s.downedTitle,
                sub = s.downedSub,
                reviveLabel = s.revivingLabel,
                progress = hud.reviveProgress
            )
        }

        // Layer 7: Found-Footage Lore Note Reader Modal
        if (activeNoteVisible) {
            val note = LoreCatalog.get(hud.activeNoteId)
            LoreNoteModal(
                code = note.code,
                title = if (settings.lang == AppLang.EN) note.titleEn else note.titleTr,
                body = if (settings.lang == AppLang.EN) note.bodyEn else note.bodyTr,
                header = s.foundLogHeader,
                dismissText = s.logDismiss,
                onDismiss = { dismissedNoteId = hud.activeNoteId }
            )
        }

        // Layer 7b: Smooth VHS Noclip Level Transition Overlay (combines engine + local biome-switch pulse)
        val fxIntensity = maxOf(hud.transitionFx, localTransitionPulse.value).coerceIn(0f, 1f)
        if (fxIntensity > 0.01f) {
            LevelTransitionOverlay(
                intensity = fxIntensity,
                accentColor = currentLevel.accentColor
            )
        }

        // Layer 8: Pause Menu
        AnimatedVisibility(visible = paused, enter = fadeIn(), exit = fadeOut()) {
            PauseOverlay(
                isOnline = isOnlineRoom,
                onResume = { paused = false },
                onSettings = onOpenSettings,
                onReturnLobby = {
                    paused = false
                    onReturnToLobby()
                },
                onReturnMenu = {
                    paused = false
                    onReturnToMenu()
                }
            )
        }
    }
}

@Composable
private fun VitalSlimBar(label: String, fraction: Float, color: Color) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(5.dp)
    ) {
        Text(
            text = label,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 8.sp,
            letterSpacing = 0.6.sp,
            color = LiminalColors.BoneMuted,
            modifier = Modifier.width(30.dp)
        )
        Box(
            modifier = Modifier
                .width(92.dp)
                .height(4.dp)
                .clip(RoundedCornerShape(2.dp))
                .background(Color(0x660A0C09))
                .border(0.5.dp, Color(0x33EDE8D8), RoundedCornerShape(2.dp))
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(fraction.coerceIn(0f, 1f))
                    .height(4.dp)
                    .background(color)
            )
        }
    }
}

@Composable
private fun TelemetryChip(text: String, color: Color) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(3.dp))
            .background(Color(0x9A0B0D09))
            .border(0.7.dp, color.copy(alpha = 0.42f), RoundedCornerShape(3.dp))
            .padding(horizontal = 6.dp, vertical = 4.dp)
    ) {
        Text(
            text = text,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.SemiBold,
            fontSize = 9.sp,
            color = color,
            style = TnumStyle
        )
    }
}

@Composable
private fun HudMiniIconButton(
    icon: ImageVector,
    active: Boolean,
    accent: Color,
    onClick: () -> Unit
) {
    val shape = RoundedCornerShape(3.dp)
    Box(
        modifier = Modifier
            .size(30.dp)
            .clip(shape)
            .background(if (active) accent.copy(alpha = 0.24f) else Color(0x9A0B0D09))
            .border(0.9.dp, if (active) accent else LiminalColors.HairlineSubtle, shape)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        Icon(icon, contentDescription = null, tint = if (active) accent else LiminalColors.BoneWhite, modifier = Modifier.size(16.dp))
    }
}

/** Horizontal VHS compass strip projecting cardinal headings + teammate/ping/fuse/exit bearings. */
@Composable
private fun CompassStrip(
    yawRad: Float,
    markers: List<HudMarker>,
    modifier: Modifier = Modifier
) {
    val headingDeg = (((yawRad * 180.0 / PI) % 360.0) + 360.0).toFloat() % 360f
    Box(
        modifier = modifier
            .height(26.dp)
            .clip(RoundedCornerShape(3.dp))
            .background(Color(0x880B0D09))
            .border(0.8.dp, LiminalColors.HairlineAmber, RoundedCornerShape(3.dp))
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val w = size.width
            val h = size.height
            val cx = w * 0.5f
            val pxPerDeg = w / 120f // 120° horizontal span

            // Tick marks every 15°
            for (deg in 0 until 360 step 15) {
                var diff = (deg - headingDeg)
                if (diff > 180f) diff -= 360f
                if (diff < -180f) diff += 360f
                if (diff in -60f..60f) {
                    val x = cx + diff * pxPerDeg
                    val major = deg % 45 == 0
                    drawLine(
                        color = if (major) LiminalColors.AmberPhosphor.copy(alpha = 0.7f) else Color(0x44EDE8D8),
                        start = Offset(x, if (major) h - 10f else h - 6f),
                        end = Offset(x, h - 2f),
                        strokeWidth = if (major) 1.6f else 1f
                    )
                }
            }

            // Projected markers (bearing_deg is relative to player forward or absolute? Handle relative gracefully!)
            markers.forEach { m ->
                var diff = m.bearingDeg
                if (diff > 180f) diff -= 360f
                if (diff < -180f) diff += 360f
                if (diff in -58f..58f) {
                    val x = cx + diff * pxPerDeg
                    val c = markerColor(m.kind)
                    drawCircle(color = c, radius = 3.5.dp.toPx(), center = Offset(x, h * 0.36f))
                }
            }

            // Center reticle needle
            drawLine(
                color = LiminalColors.AmberPhosphor,
                start = Offset(cx, 0f),
                end = Offset(cx, 7.dp.toPx()),
                strokeWidth = 2f
            )
        }
        Text(
            text = "%03d°".format(headingDeg.toInt()),
            fontFamily = MonoFamily,
            fontSize = 8.sp,
            fontWeight = FontWeight.Bold,
            color = LiminalColors.BoneWhite,
            style = TnumStyle,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(bottom = 1.dp)
        )
    }
}

/** Circular VHS radar minimap showing nearby teammates, fuses, exits, pings, and threats. */
@Composable
private fun VhsRadarMinimap(
    yawRad: Float,
    markers: List<HudMarker>,
    entityDanger: Float,
    size: Dp
) {
    val maxRange = 48f
    Box(
        modifier = Modifier
            .size(size)
            .clip(CircleShape)
            .background(Color(0x9E0B0E0A))
            .border(
                1.dp,
                if (entityDanger > 0.35f) LiminalColors.EmergencyCrimson else LiminalColors.HairlineAmber,
                CircleShape
            )
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val cx = this.size.width * 0.5f
            val cy = this.size.height * 0.5f
            val r = this.size.minDimension * 0.46f

            // Concentric range rings & crosshairs
            drawCircle(color = Color(0x30E8C547), radius = r * 0.5f, center = Offset(cx, cy), style = Stroke(1f))
            drawCircle(color = Color(0x45E8C547), radius = r, center = Offset(cx, cy), style = Stroke(1f))
            drawLine(Color(0x28EDE8D8), Offset(cx - r, cy), Offset(cx + r, cy), 1f)
            drawLine(Color(0x28EDE8D8), Offset(cx, cy - r), Offset(cx, cy + r), 1f)

            // Forward view cone (always up on radar)
            drawArc(
                color = LiminalColors.AmberPhosphor.copy(alpha = 0.16f),
                startAngle = -125f,
                sweepAngle = 70f,
                useCenter = true,
                topLeft = Offset(cx - r, cy - r),
                size = Size(r * 2f, r * 2f)
            )

            // Blips projected by bearing_deg (0° = straight ahead/up) & dist
            markers.forEach { m ->
                val norm = (m.dist / maxRange).coerceIn(0.08f, 0.94f)
                val rad = (m.bearingDeg - 90f) * (PI / 180.0)
                val bx = cx + (cos(rad) * norm * r).toFloat()
                val by = cy + (sin(rad) * norm * r).toFloat()
                drawCircle(color = markerColor(m.kind), radius = 3.dp.toPx(), center = Offset(bx, by))
            }

            // Center player pip
            drawCircle(color = LiminalColors.BoneWhite, radius = 2.6.dp.toPx(), center = Offset(cx, cy))
        }
    }
}

private fun markerColor(kind: String): Color = when (kind) {
    "teammate" -> LiminalColors.PhosphorCyan
    "fuse" -> LiminalColors.AmberPhosphor
    "exit" -> LiminalColors.SignalGreen
    "entity" -> LiminalColors.EmergencyCrimson
    else -> LiminalColors.HazardOrange
}

/** Smooth virtual analog joystick returning normalized (moveX, moveZ) in [-1, 1]. */
@Composable
private fun VirtualJoystick(
    modifier: Modifier = Modifier,
    size: Dp = 128.dp,
    onVectorChanged: (Float, Float) -> Unit
) {
    val density = LocalDensity.current
    val radiusPx = with(density) { (size / 2f).toPx() * 0.72f }
    var knobOffset by remember { mutableStateOf(Offset.Zero) }
    var active by remember { mutableStateOf(false) }

    Box(
        modifier = modifier
            .size(size)
            .pointerInput(radiusPx) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val center = Offset(this.size.width / 2f, this.size.height / 2f)
                    active = true

                    fun update(pos: Offset) {
                        val delta = pos - center
                        val dist = hypot(delta.x, delta.y)
                        val clamped = if (dist > radiusPx) delta * (radiusPx / dist) else delta
                        knobOffset = clamped
                        val nx = clamped.x / radiusPx
                        val ny = clamped.y / radiusPx
                        val mag = hypot(nx, ny)
                        if (mag < 0.08f) {
                            onVectorChanged(0f, 0f)
                        } else {
                            // Up on screen (negative ny) => +moveZ forward
                            onVectorChanged(nx.coerceIn(-1f, 1f), (-ny).coerceIn(-1f, 1f))
                        }
                    }

                    update(down.position)
                    down.consume()
                    while (true) {
                        val event = awaitPointerEvent()
                        val ch = event.changes.firstOrNull { it.id == down.id } ?: break
                        if (!ch.pressed) break
                        update(ch.position)
                        ch.consume()
                    }
                    active = false
                    knobOffset = Offset.Zero
                    onVectorChanged(0f, 0f)
                }
            },
        contentAlignment = Alignment.Center
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val c = Offset(this.size.width / 2f, this.size.height / 2f)
            val outerR = this.size.minDimension * 0.45f
            drawCircle(
                color = Color(if (active) 0x55121610 else 0x380E100C),
                radius = outerR,
                center = c
            )
            drawCircle(
                color = if (active) LiminalColors.AmberPhosphor.copy(alpha = 0.72f) else LiminalColors.HairlineAmber,
                radius = outerR,
                center = c,
                style = Stroke(1.6.dp.toPx())
            )
            // Subtle directional ticks
            drawLine(LiminalColors.AmberDim, Offset(c.x, c.y - outerR + 6f), Offset(c.x, c.y - outerR + 16f), 1.5f)
            drawLine(LiminalColors.AmberDim, Offset(c.x, c.y + outerR - 16f), Offset(c.x, c.y + outerR - 6f), 1.5f)
            drawLine(LiminalColors.AmberDim, Offset(c.x - outerR + 6f, c.y), Offset(c.x - outerR + 16f, c.y), 1.5f)
            drawLine(LiminalColors.AmberDim, Offset(c.x + outerR - 16f, c.y), Offset(c.x + outerR - 6f, c.y), 1.5f)

            val kc = c + knobOffset
            drawCircle(
                color = if (active) LiminalColors.AmberPhosphor.copy(alpha = 0.34f) else Color(0x66EDE8D8),
                radius = outerR * 0.42f,
                center = kc
            )
            drawCircle(
                color = if (active) LiminalColors.AmberPhosphor else LiminalColors.BoneWhite.copy(alpha = 0.75f),
                radius = outerR * 0.42f,
                center = kc,
                style = Stroke(2.dp.toPx())
            )
        }
    }
}

@Composable
private fun HudCircleButton(
    icon: ImageVector,
    label: String,
    accent: Color,
    size: Dp = 50.dp,
    badge: String? = null,
    active: Boolean = false,
    enabled: Boolean = true,
    onClick: () -> Unit
) {
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed) 0.88f else if (active) 1.04f else 1f,
        animationSpec = spring(dampingRatio = Spring.DampingRatioMediumBouncy, stiffness = Spring.StiffnessMediumLow),
        label = "hudBtnScale"
    )
    val bgColor by animateColorAsState(
        targetValue = when {
            !enabled -> Color(0x440D0F0B)
            active -> accent.copy(alpha = 0.32f)
            pressed -> accent.copy(alpha = 0.22f)
            else -> Color(0x9E0E100C)
        },
        animationSpec = tween(140),
        label = "hudBtnBg"
    )
    val borderColor by animateColorAsState(
        targetValue = when {
            !enabled -> LiminalColors.HairlineSubtle
            active || pressed -> accent
            else -> accent.copy(alpha = 0.52f)
        },
        animationSpec = tween(140),
        label = "hudBtnBorder"
    )
    Box(
        modifier = Modifier
            .size(size)
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
            }
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .clip(CircleShape)
                .background(bgColor)
                .border(
                    width = if (active || pressed) 2.dp else 1.dp,
                    color = borderColor,
                    shape = CircleShape
                )
                .clickable(
                    interactionSource = interactionSource,
                    indication = null,
                    enabled = enabled,
                    onClick = onClick
                ),
            contentAlignment = Alignment.Center
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Icon(
                    imageVector = icon,
                    contentDescription = label,
                    tint = if (enabled) (if (active) accent else LiminalColors.BoneWhite) else LiminalColors.BoneFaint,
                    modifier = Modifier.size(size * 0.40f)
                )
                Text(
                    text = label,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 6.5.sp,
                    letterSpacing = 0.4.sp,
                    color = if (enabled) accent.copy(alpha = 0.92f) else LiminalColors.BoneFaint,
                    maxLines = 1
                )
            }
        }
        if (badge != null) {
            Box(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .size(18.dp)
                    .clip(CircleShape)
                    .background(if (enabled) accent else Color(0xFF33362F))
                    .border(1.dp, LiminalColors.ObsidianDeep, CircleShape),
                contentAlignment = Alignment.Center
            ) {
                Text(
                    text = badge,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Black,
                    fontSize = 9.sp,
                    color = LiminalColors.ObsidianDeep
                )
            }
        }
    }
}

@Composable
private fun FlashlightRingButton(
    on: Boolean,
    batteryPct: Float,
    label: String,
    onClick: () -> Unit
) {
    val ringColor = when {
        batteryPct < 0.2f -> LiminalColors.EmergencyCrimson
        on -> Color(0xFFFFEE96)
        else -> LiminalColors.BoneMuted
    }
    Box(
        modifier = Modifier
            .size(56.dp)
            .clip(CircleShape)
            .background(if (on) Color(0x38E8C547) else Color(0x9E0E100C))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val stroke = 2.6.dp.toPx()
            val inset = stroke
            val arcSize = Size(size.width - inset * 2f, size.height - inset * 2f)
            drawArc(
                color = Color(0x38EDE8D8),
                startAngle = 0f,
                sweepAngle = 360f,
                useCenter = false,
                topLeft = Offset(inset, inset),
                size = arcSize,
                style = Stroke(stroke)
            )
            drawArc(
                color = ringColor,
                startAngle = -90f,
                sweepAngle = 360f * batteryPct.coerceIn(0f, 1f),
                useCenter = false,
                topLeft = Offset(inset, inset),
                size = arcSize,
                style = Stroke(stroke, cap = StrokeCap.Round)
            )
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Icon(
                imageVector = if (on) Icons.Rounded.FlashlightOn else Icons.Rounded.FlashlightOff,
                contentDescription = label,
                tint = ringColor,
                modifier = Modifier.size(21.dp)
            )
            Text(
                text = "${(batteryPct * 100).toInt()}%",
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 7.sp,
                color = ringColor,
                style = TnumStyle
            )
        }
    }
}

@Composable
private fun HoldInteractButton(
    highlighted: Boolean,
    label: String,
    onHeldChanged: (Boolean) -> Unit
) {
    var held by remember { mutableStateOf(false) }
    val accent = if (highlighted || held) LiminalColors.AmberPhosphor else LiminalColors.BoneWhite
    Box(
        modifier = Modifier
            .size(64.dp)
            .clip(CircleShape)
            .background(
                when {
                    held -> LiminalColors.AmberPhosphor.copy(alpha = 0.42f)
                    highlighted -> LiminalColors.AmberPhosphor.copy(alpha = 0.24f)
                    else -> Color(0xA60E100C)
                }
            )
            .border(if (highlighted || held) 2.2.dp else 1.dp, accent, CircleShape)
            .pointerInput(Unit) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    held = true
                    onHeldChanged(true)
                    down.consume()
                    while (true) {
                        val ev = awaitPointerEvent()
                        val ch = ev.changes.firstOrNull { it.id == down.id } ?: break
                        if (!ch.pressed) break
                        ch.consume()
                    }
                    held = false
                    onHeldChanged(false)
                }
            },
        contentAlignment = Alignment.Center
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Icon(
                imageVector = Icons.Rounded.TouchApp,
                contentDescription = label,
                tint = accent,
                modifier = Modifier.size(24.dp)
            )
            Text(
                text = label,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 7.5.sp,
                letterSpacing = 0.5.sp,
                color = accent
            )
        }
    }
}

@Composable
private fun PingActionChip(label: String, color: Color, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(3.dp))
            .background(color.copy(alpha = 0.16f))
            .border(0.8.dp, color.copy(alpha = 0.7f), RoundedCornerShape(3.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 8.dp, vertical = 5.dp)
    ) {
        Text(
            text = label,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 9.sp,
            color = color
        )
    }
}

@Composable
private fun InGameChatPanel(
    messages: List<ChatEntryModel>,
    draft: String,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onClose: () -> Unit
) {
    val s = LocalAppStrings.current
    val listState = rememberLazyListState()
    LaunchedEffect(messages.size) {
        if (messages.isNotEmpty()) listState.animateScrollToItem(messages.lastIndex)
    }

    TacticalPanel(
        modifier = Modifier
            .width(252.dp)
            .height(176.dp),
        backgroundColor = Color(0xDC0E100C),
        borderColor = LiminalColors.PhosphorCyan.copy(alpha = 0.55f),
        cornerColor = LiminalColors.PhosphorCyan
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(8.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(s.chatHeader, fontFamily = MonoFamily, fontWeight = FontWeight.Bold, fontSize = 11.sp, color = LiminalColors.PhosphorCyan)
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clickable(onClick = onClose),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(Icons.Rounded.Close, contentDescription = s.close, tint = LiminalColors.BoneMuted, modifier = Modifier.size(16.dp))
                }
            }
            LazyColumn(state = listState, modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                items(messages) { entry ->
                    Text(
                        text = if (entry.isSystem) "[SYS] ${entry.text}" else "${entry.senderName}: ${entry.text}",
                        fontFamily = MonoFamily,
                        fontSize = 10.5.sp,
                        color = if (entry.isSystem) LiminalColors.AmberPhosphor else LiminalColors.BoneWhite
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(34.dp)
                        .clip(RoundedCornerShape(3.dp))
                        .background(Color(0x99070906))
                        .border(0.8.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                        .padding(horizontal = 8.dp),
                    contentAlignment = Alignment.CenterStart
                ) {
                    if (draft.isEmpty()) Text(s.chatHint, fontFamily = MonoFamily, fontSize = 10.5.sp, color = LiminalColors.BoneFaint)
                    BasicTextField(
                        value = draft,
                        onValueChange = onDraftChange,
                        singleLine = true,
                        cursorBrush = SolidColor(LiminalColors.PhosphorCyan),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                        textStyle = TextStyle(fontFamily = MonoFamily, fontSize = 11.sp, color = LiminalColors.BoneWhite),
                        modifier = Modifier.fillMaxWidth()
                    )
                }
                Box(
                    modifier = Modifier
                        .size(34.dp)
                        .clip(RoundedCornerShape(3.dp))
                        .background(LiminalColors.PhosphorCyan)
                        .clickable(onClick = onSend),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(Icons.AutoMirrored.Rounded.Send, contentDescription = s.send, tint = LiminalColors.ObsidianDeep, modifier = Modifier.size(16.dp))
                }
            }
        }
    }
}

@Composable
private fun DownedOverlay(
    title: String,
    sub: String,
    reviveLabel: String,
    progress: Float
) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.radialGradient(
                    listOf(Color(0x28400A08), Color(0x9E260504))
                )
            ),
        contentAlignment = Alignment.Center
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (progress > 0.01f) {
                Box(modifier = Modifier.size(74.dp), contentAlignment = Alignment.Center) {
                    Canvas(modifier = Modifier.fillMaxSize()) {
                        val s = 5.dp.toPx()
                        drawArc(Color(0x44FFFFFF), 0f, 360f, false, style = Stroke(s))
                        drawArc(LiminalColors.SignalGreen, -90f, 360f * progress, false, style = Stroke(s, cap = StrokeCap.Round))
                    }
                    Text(
                        text = "${(progress * 100).toInt()}%",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 14.sp,
                        color = LiminalColors.SignalGreen,
                        style = TnumStyle
                    )
                }
                Text(reviveLabel, fontFamily = MonoFamily, fontWeight = FontWeight.Bold, fontSize = 11.sp, letterSpacing = 1.4.sp, color = LiminalColors.SignalGreen)
            }
            Text(title, fontFamily = MonoFamily, fontWeight = FontWeight.Black, fontSize = 20.sp, letterSpacing = 2.4.sp, color = LiminalColors.EmergencyCrimson)
            Text(sub, fontFamily = MonoFamily, fontSize = 11.sp, color = LiminalColors.BoneWhite)
        }
    }
}

@Composable
private fun LoreNoteModal(
    code: String,
    title: String,
    body: String,
    header: String,
    dismissText: String,
    onDismiss: () -> Unit
) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xAD050704))
            .clickable(onClick = onDismiss)
            .padding(24.dp),
        contentAlignment = Alignment.Center
    ) {
        // Aged archival paper card
        Column(
            modifier = Modifier
                .width(460.dp)
                .clip(RoundedCornerShape(3.dp))
                .background(LiminalColors.TapePaper)
                .border(2.dp, Color(0xFF4A422B), RoundedCornerShape(3.dp))
                .clickable(enabled = false) {}
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Icon(Icons.Rounded.Description, contentDescription = null, tint = LiminalColors.TapeInk, modifier = Modifier.size(16.dp))
                    Text(
                        text = "$header // $code",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 11.sp,
                        letterSpacing = 1.2.sp,
                        color = Color(0xFF5D5337)
                    )
                }
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .clickable(onClick = onDismiss),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(Icons.Rounded.Close, contentDescription = dismissText, tint = LiminalColors.TapeInk, modifier = Modifier.size(20.dp))
                }
            }
            Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(Color(0x441E1C15)))
            Text(
                text = title,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Black,
                fontSize = 15.sp,
                color = LiminalColors.TapeInk
            )
            Text(
                text = body,
                fontFamily = MonoFamily,
                fontSize = 12.sp,
                lineHeight = 18.sp,
                color = Color(0xFF28251C)
            )
            Spacer(Modifier.height(4.dp))
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                TacticalButton(
                    text = dismissText,
                    accent = LiminalColors.TapeInk,
                    filled = true,
                    height = 34.dp,
                    onClick = onDismiss
                )
            }
        }
    }
}

@Composable
private fun PauseOverlay(
    isOnline: Boolean,
    onResume: () -> Unit,
    onSettings: () -> Unit,
    onReturnLobby: () -> Unit,
    onReturnMenu: () -> Unit
) {
    val s = LocalAppStrings.current
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xB8060805)),
        contentAlignment = Alignment.Center
    ) {
        TacticalPanel(
            modifier = Modifier.width(340.dp),
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = LiminalColors.AmberPhosphor.copy(alpha = 0.7f)
        ) {
            Column(
                modifier = Modifier.padding(18.dp),
                verticalArrangement = Arrangement.spacedBy(9.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                Text(
                    text = s.pauseTitle,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Black,
                    fontSize = 15.sp,
                    letterSpacing = 2.sp,
                    color = LiminalColors.AmberPhosphor
                )
                HazardStripeBar(height = 3.dp)
                Spacer(Modifier.height(2.dp))
                TacticalButton(s.resume, onResume, icon = Icons.Rounded.PlayArrow, filled = true, modifier = Modifier.fillMaxWidth())
                TacticalButton(s.settingsTitle, onSettings, icon = Icons.Rounded.Settings, accent = LiminalColors.BoneWhite, modifier = Modifier.fillMaxWidth())
                if (isOnline) {
                    TacticalButton(s.returnLobby, onReturnLobby, icon = Icons.Rounded.Groups, accent = LiminalColors.PhosphorCyan, modifier = Modifier.fillMaxWidth())
                }
                TacticalButton(s.returnMenu, onReturnMenu, icon = Icons.AutoMirrored.Rounded.ExitToApp, accent = LiminalColors.EmergencyCrimson, modifier = Modifier.fillMaxWidth())
            }
        }
    }
}

@Composable
fun EndRunScreen(
    stats: RunStatsModel?,
    isOnline: Boolean,
    reward: com.liminal.backrooms.RunRewardBreakdown? = null,
    onPlayAgain: () -> Unit,
    onReturnLobby: () -> Unit,
    onReturnMenu: () -> Unit
) {
    val s = LocalAppStrings.current
    val escaped = stats?.reason?.contains("escape", ignoreCase = true) == true || (stats?.escapes ?: 0) > 0
    val accent = if (escaped) LiminalColors.SignalGreen else LiminalColors.EmergencyCrimson

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xCA060805)),
        contentAlignment = Alignment.Center
    ) {
        CamcorderCornerBrackets(color = accent.copy(alpha = 0.5f))
        TacticalPanel(
            modifier = Modifier.width(540.dp),
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = accent.copy(alpha = 0.72f),
            cornerColor = accent
        ) {
            Column(
                modifier = Modifier.padding(18.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Icon(
                        imageVector = if (escaped) Icons.Rounded.LocationOn else Icons.Rounded.Warning,
                        contentDescription = null,
                        tint = accent,
                        modifier = Modifier.size(22.dp)
                    )
                    Text(
                        text = if (escaped) s.escapedTitle else s.wipeTitle,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 16.sp,
                        letterSpacing = 1.8.sp,
                        color = accent,
                        textAlign = TextAlign.Center
                    )
                }
                HazardStripeBar(color = accent, height = 3.dp)

                // 6-Tile Tabular Stats Grid
                val st = stats ?: RunStatsModel()
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    StatTile(s.statTime, formatTimecode(st.elapsedSec), LiminalColors.BoneWhite, Modifier.weight(1f))
                    StatTile(s.statDistance, "%.0fm".format(st.maxDistanceM), LiminalColors.AmberPhosphor, Modifier.weight(1f))
                    StatTile(s.statEscapes, st.escapes.toString(), LiminalColors.SignalGreen, Modifier.weight(1f))
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    StatTile(s.statFuses, st.fusesActivated.toString(), LiminalColors.AmberPhosphor, Modifier.weight(1f))
                    StatTile(s.statNotes, st.notesFound.toString(), LiminalColors.PhosphorCyan, Modifier.weight(1f))
                    StatTile(s.statRevives, st.revives.toString(), LiminalColors.HazardOrange, Modifier.weight(1f))
                }

                // Phase 3 Progression Reward Strip
                if (reward != null) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(3.dp))
                            .background(Color(0xB8181D13))
                            .border(1.dp, LiminalColors.AmberPhosphor.copy(alpha = 0.6f), RoundedCornerShape(3.dp))
                            .padding(horizontal = 12.dp, vertical = 8.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Column {
                            Text(
                                text = s.rewardEarnedHeader,
                                fontFamily = MonoFamily,
                                fontSize = 8.sp,
                                color = LiminalColors.BoneMuted
                            )
                            Text(
                                text = "+${reward.xpEarned} XP  ·  +${reward.bpEarned} BP  ·  +${reward.seasonXpEarned} S-XP",
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Black,
                                fontSize = 11.5.sp,
                                color = LiminalColors.AmberPhosphor,
                                style = TnumStyle
                            )
                        }
                        if (reward.leveledUp) {
                            StatusPill("${s.levelUpBadge} LV ${reward.newLevel}", LiminalColors.SignalGreen)
                        } else {
                            StatusPill("LV ${reward.newLevel}", LiminalColors.PhosphorCyan)
                        }
                    }
                }

                Spacer(Modifier.height(2.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    if (isOnline) {
                        TacticalButton(s.returnLobby, onReturnLobby, icon = Icons.Rounded.Groups, accent = LiminalColors.PhosphorCyan, filled = true, modifier = Modifier.weight(1f))
                    } else {
                        TacticalButton(s.playAgain, onPlayAgain, icon = Icons.Rounded.PlayArrow, accent = LiminalColors.AmberPhosphor, filled = true, modifier = Modifier.weight(1f))
                    }
                    TacticalButton(s.returnMenu, onReturnMenu, icon = Icons.AutoMirrored.Rounded.ExitToApp, accent = LiminalColors.BoneWhite, modifier = Modifier.weight(1f))
                }
            }
        }
    }
}

@Composable
private fun StatTile(label: String, value: String, color: Color, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(3.dp)
    Column(
        modifier = modifier
            .clip(shape)
            .background(Color(0x88141812))
            .border(0.8.dp, color.copy(alpha = 0.35f), shape)
            .padding(vertical = 8.dp, horizontal = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        Text(
            text = label,
            fontFamily = MonoFamily,
            fontSize = 8.5.sp,
            letterSpacing = 0.8.sp,
            color = LiminalColors.BoneMuted
        )
        Text(
            text = value,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Black,
            fontSize = 15.sp,
            color = color,
            style = TnumStyle
        )
    }
}

/** Sleek translucent VHS toast shown for 6s when entering or transitioning into a canonical level. */
@Composable
private fun LevelArrivalBanner(
    level: LevelInfo,
    lang: AppLang,
    onDismiss: () -> Unit
) {
    val s = LocalAppStrings.current
    val accent = level.accentColor
    val hzColor = levelHazardColor(level)
    val progress = remember(level.id) { Animatable(1f) }
    LaunchedEffect(level.id) {
        progress.snapTo(1f)
        progress.animateTo(
            targetValue = 0f,
            animationSpec = tween(durationMillis = 6000, easing = LinearEasing)
        )
    }

    val shape = RoundedCornerShape(3.dp)
    Column(
        modifier = Modifier
            .width(340.dp)
            .clip(shape)
            .background(
                Brush.horizontalGradient(
                    listOf(
                        Color(0xD80A0D09),
                        Color(0xC80F130D),
                        Color(0xD80A0D09)
                    )
                )
            )
            .border(1.dp, accent.copy(alpha = 0.65f), shape)
            .clickable(onClick = onDismiss)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Box(
                modifier = Modifier
                    .width(3.5.dp)
                    .height(34.dp)
                    .clip(RoundedCornerShape(1.dp))
                    .background(accent)
            )
            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = "${level.code} · ${level.name(lang).uppercase()}",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 10.sp,
                        letterSpacing = 0.8.sp,
                        color = accent,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false)
                    )
                    Spacer(Modifier.width(6.dp))
                    StatusPill(level.hazard(lang), hzColor)
                }
                Text(
                    text = "${s.levelArrivalTag}: ${level.rule(lang)}",
                    fontFamily = MonoFamily,
                    fontSize = 8.8.sp,
                    lineHeight = 12.sp,
                    color = LiminalColors.BoneWhite.copy(alpha = 0.9f),
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
        // Subtle 6s VHS countdown hairline
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(2.dp)
                .background(Color(0x33EDE8D8))
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(progress.value.coerceIn(0f, 1f))
                    .height(2.dp)
                    .background(accent)
            )
        }
    }
}

/** Smooth VHS noclip tracking dip and accent scanline pulse during level transitions. */
@Composable
private fun LevelTransitionOverlay(
    intensity: Float,
    accentColor: Color
) {
    val t = intensity.coerceIn(0f, 1f)
    Canvas(modifier = Modifier.fillMaxSize()) {
        val w = size.width
        val h = size.height
        // Smooth obsidian blackout/re-exposure dip
        drawRect(
            color = Color.Black.copy(alpha = (t * t * 0.72f).coerceIn(0f, 0.75f))
        )
        // Subtle VHS horizontal tracking bands accented with the destination level hue
        val bandY1 = h * (0.22f + (1f - t) * 0.52f)
        val bandY2 = h * (0.76f - (1f - t) * 0.44f)
        drawRect(
            color = accentColor.copy(alpha = t * 0.24f),
            topLeft = Offset(0f, bandY1),
            size = Size(w, 6.dp.toPx() * (0.5f + t))
        )
        drawRect(
            color = Color(0xFFEDE8D8).copy(alpha = t * 0.16f),
            topLeft = Offset(0f, bandY2),
            size = Size(w, 3.dp.toPx())
        )
        // Edge vignette ring tinted toward target level
        drawRect(
            brush = Brush.radialGradient(
                colors = listOf(Color.Transparent, accentColor.copy(alpha = t * 0.34f)),
                center = Offset(w * 0.5f, h * 0.5f),
                radius = maxOf(w, h) * 0.72f
            )
        )
    }
}

