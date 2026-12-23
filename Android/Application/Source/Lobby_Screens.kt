package com.liminal.backrooms.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.widget.Toast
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
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.ExitToApp
import androidx.compose.material.icons.automirrored.rounded.Send
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Groups
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.PersonRemove
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material.icons.rounded.WifiOff
import androidx.compose.material3.Icon
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.AppStrings
import com.liminal.backrooms.BiomeLockOpt
import com.liminal.backrooms.ChatEntryModel
import com.liminal.backrooms.DifficultyOpt
import com.liminal.backrooms.EngineState
import com.liminal.backrooms.GameModeOpt
import com.liminal.backrooms.GameSettings
import com.liminal.backrooms.HazmatSwatch
import com.liminal.backrooms.LocalAppStrings
import com.liminal.backrooms.PlayerLobbyModel
import com.liminal.backrooms.ProtocolCodec
import com.liminal.backrooms.RoomSettingsModel
import com.liminal.backrooms.RoomSnapshotModel
import com.liminal.backrooms.RoomSummaryModel
import kotlin.random.Random

@Composable
fun ServerBrowserScreen(
    engine: EngineState,
    settings: GameSettings,
    onServerUrlChange: (String) -> Unit,
    onColorChange: (Int) -> Unit,
    onConnect: (String) -> Unit,
    onDisconnect: () -> Unit,
    onSendClientJson: (String) -> Unit,
    onBackToMenu: () -> Unit
) {
    val s = LocalAppStrings.current
    var urlDraft by remember(settings.serverUrl) { mutableStateOf(settings.serverUrl) }
    var joinCode by remember { mutableStateOf("") }
    var showCreateDialog by remember { mutableStateOf(false) }

    val isConnecting = engine.mode == "connecting"
    val isConnected = engine.connected

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    listOf(Color(0xD4080A07), Color(0x9C0A0D09), Color(0xD8080A07))
                )
            )
    ) {
        CamcorderCornerBrackets()

        Column(
            modifier = Modifier
                .fillMaxSize()
                .safeDrawingPadding()
                .padding(horizontal = 20.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            // Top bar
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    TacticalButton(
                        text = s.back,
                        icon = Icons.AutoMirrored.Rounded.ArrowBack,
                        accent = LiminalColors.BoneWhite,
                        height = 34.dp,
                        onClick = onBackToMenu
                    )
                    Text(
                        text = s.serverBrowserTitle,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 14.sp,
                        letterSpacing = 1.4.sp,
                        color = LiminalColors.PhosphorCyan
                    )
                }

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    val statusColor = when {
                        isConnected -> LiminalColors.SignalGreen
                        isConnecting -> LiminalColors.AmberPhosphor
                        else -> LiminalColors.EmergencyCrimson
                    }
                    val statusText = when {
                        isConnected -> "${s.connected} · ${engine.rttMs}ms"
                        isConnecting -> s.connecting
                        else -> s.offline
                    }
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(3.dp))
                            .background(statusColor.copy(alpha = 0.14f))
                            .border(1.dp, statusColor.copy(alpha = 0.6f), RoundedCornerShape(3.dp))
                            .padding(horizontal = 8.dp, vertical = 5.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(5.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(7.dp)
                                .clip(CircleShape)
                                .background(statusColor)
                        )
                        Text(
                            text = statusText,
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 10.sp,
                            color = statusColor,
                            style = TnumStyle
                        )
                    }
                    TacticalButton(
                        text = s.refresh,
                        icon = Icons.Rounded.Refresh,
                        accent = LiminalColors.AmberPhosphor,
                        height = 34.dp,
                        enabled = isConnected,
                        onClick = { onSendClientJson(ProtocolCodec.listRooms()) }
                    )
                }
            }

            // Server Connection Strip
            TacticalPanel(
                modifier = Modifier.fillMaxWidth(),
                showCorners = false
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp, vertical = 7.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = s.serverUrlLabel,
                        fontFamily = MonoFamily,
                        fontSize = 8.5.sp,
                        letterSpacing = 0.6.sp,
                        color = LiminalColors.BoneMuted
                    )
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(32.dp)
                            .clip(RoundedCornerShape(3.dp))
                            .background(Color(0x99080A07))
                            .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                            .padding(horizontal = 8.dp),
                        contentAlignment = Alignment.CenterStart
                    ) {
                        BasicTextField(
                            value = urlDraft,
                            onValueChange = { urlDraft = it },
                            singleLine = true,
                            cursorBrush = SolidColor(LiminalColors.PhosphorCyan),
                            textStyle = TextStyle(
                                fontFamily = MonoFamily,
                                fontSize = 10.5.sp,
                                color = LiminalColors.BoneWhite
                            ),
                            modifier = Modifier.fillMaxWidth()
                        )
                    }
                    TacticalChip(s.presetEmulator, selected = urlDraft == "ws://10.0.2.2:8080/ws", onClick = {
                        urlDraft = "ws://10.0.2.2:8080/ws"
                        onServerUrlChange(urlDraft)
                    }, accent = LiminalColors.PhosphorCyan)
                    TacticalChip(s.presetLocal, selected = urlDraft == "ws://127.0.0.1:8080/ws", onClick = {
                        urlDraft = "ws://127.0.0.1:8080/ws"
                        onServerUrlChange(urlDraft)
                    }, accent = LiminalColors.PhosphorCyan)
                    TacticalChip(s.presetCloud, selected = urlDraft.startsWith("wss://"), onClick = {
                        if (!urlDraft.startsWith("wss://") || urlDraft == "wss://") {
                            urlDraft = "wss://backrooms.eaquel.blahaj.tr/ws"
                        }
                        onServerUrlChange(urlDraft)
                    }, accent = LiminalColors.AmberPhosphor)

                    if (isConnected) {
                        TacticalButton(
                            text = s.disconnect,
                            icon = Icons.Rounded.WifiOff,
                            accent = LiminalColors.EmergencyCrimson,
                            height = 32.dp,
                            onClick = onDisconnect
                        )
                    } else {
                        TacticalButton(
                            text = s.connect,
                            icon = Icons.Rounded.Wifi,
                            accent = LiminalColors.SignalGreen,
                            filled = !isConnecting,
                            enabled = !isConnecting && urlDraft.isNotBlank(),
                            height = 32.dp,
                            onClick = {
                                onServerUrlChange(urlDraft.trim())
                                onConnect(urlDraft.trim())
                            }
                        )
                    }
                }
            }

            // Optional error banner
            if (engine.errorMsg.isNotBlank()) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(3.dp))
                        .background(LiminalColors.EmergencyCrimson.copy(alpha = 0.18f))
                        .border(1.dp, LiminalColors.EmergencyCrimson, RoundedCornerShape(3.dp))
                        .padding(horizontal = 10.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(Icons.Rounded.Warning, contentDescription = null, tint = LiminalColors.EmergencyCrimson, modifier = Modifier.size(16.dp))
                    Text(
                        text = "${s.errorHeader}: ${engine.errorMsg}",
                        fontFamily = MonoFamily,
                        fontSize = 10.sp,
                        color = LiminalColors.BoneWhite,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f)
                    )
                }
            }

            // Main Split Browser Content
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                // Left: Public Rooms List
                TacticalPanel(
                    modifier = Modifier
                        .weight(1.55f)
                        .fillMaxHeight()
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(10.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = "${s.publicRoomsHeader} (${engine.rooms.size})",
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 11.sp,
                                letterSpacing = 1.2.sp,
                                color = LiminalColors.AmberPhosphor
                            )
                            Text(
                                text = "WS v1",
                                fontFamily = MonoFamily,
                                fontSize = 9.sp,
                                color = LiminalColors.BoneFaint
                            )
                        }
                        HazardStripeBar(height = 2.dp)

                        if (engine.rooms.isEmpty()) {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .weight(1f),
                                contentAlignment = Alignment.Center
                            ) {
                                Text(
                                    text = s.noRooms,
                                    fontFamily = MonoFamily,
                                    fontSize = 11.sp,
                                    color = LiminalColors.BoneMuted
                                )
                            }
                        } else {
                            LazyColumn(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .weight(1f),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                                contentPadding = PaddingValues(vertical = 2.dp)
                            ) {
                                items(engine.rooms, key = { it.code }) { room ->
                                    RoomSummaryCard(
                                        room = room,
                                        enabled = isConnected,
                                        onJoin = { onSendClientJson(ProtocolCodec.joinRoom(room.code)) }
                                    )
                                }
                            }
                        }
                    }
                }

                // Right: Join by code + Create room + Visor card
                Column(
                    modifier = Modifier
                        .weight(0.9f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    // Create Room CTA
                    TacticalPanel(
                        modifier = Modifier.fillMaxWidth(),
                        borderColor = LiminalColors.AmberPhosphor.copy(alpha = 0.65f)
                    ) {
                        Column(
                            modifier = Modifier.padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Text(
                                text = s.createRoomTitle,
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 11.sp,
                                letterSpacing = 1.sp,
                                color = LiminalColors.AmberPhosphor
                            )
                            TacticalButton(
                                text = s.createRoom,
                                icon = Icons.Rounded.Add,
                                filled = true,
                                enabled = isConnected,
                                height = 40.dp,
                                modifier = Modifier.fillMaxWidth(),
                                onClick = { showCreateDialog = true }
                            )
                        }
                    }

                    // Join by Code
                    TacticalPanel(modifier = Modifier.fillMaxWidth()) {
                        Column(
                            modifier = Modifier.padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Text(
                                text = s.joinByCode,
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 11.sp,
                                letterSpacing = 1.sp,
                                color = LiminalColors.PhosphorCyan
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .height(36.dp)
                                        .clip(RoundedCornerShape(3.dp))
                                        .background(Color(0x99080A07))
                                        .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                                        .padding(horizontal = 8.dp),
                                    contentAlignment = Alignment.CenterStart
                                ) {
                                    if (joinCode.isEmpty()) {
                                        Text(
                                            text = s.roomCodePlaceholder,
                                            fontFamily = MonoFamily,
                                            fontSize = 10.sp,
                                            color = LiminalColors.BoneFaint
                                        )
                                    }
                                    BasicTextField(
                                        value = joinCode,
                                        onValueChange = { joinCode = it.uppercase().filter { ch -> ch.isLetterOrDigit() }.take(6) },
                                        singleLine = true,
                                        cursorBrush = SolidColor(LiminalColors.PhosphorCyan),
                                        textStyle = TextStyle(
                                            fontFamily = MonoFamily,
                                            fontWeight = FontWeight.Bold,
                                            fontSize = 13.sp,
                                            letterSpacing = 2.sp,
                                            color = LiminalColors.PhosphorCyan
                                        ),
                                        modifier = Modifier.fillMaxWidth()
                                    )
                                }
                                TacticalButton(
                                    text = s.join,
                                    accent = LiminalColors.PhosphorCyan,
                                    enabled = isConnected && joinCode.length >= 4,
                                    height = 36.dp,
                                    onClick = { onSendClientJson(ProtocolCodec.joinRoom(joinCode)) }
                                )
                            }
                        }
                    }

                    // Active Operative Swatch Selector
                    TacticalPanel(modifier = Modifier.fillMaxWidth()) {
                        Column(
                            modifier = Modifier.padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            Text(
                                text = "${settings.playerName} · ${s.visorLabel}",
                                fontFamily = MonoFamily,
                                fontSize = 9.5.sp,
                                color = LiminalColors.BoneMuted,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            HazmatColorSwatches(
                                selectedIdx = settings.colorIdx,
                                onSelect = {
                                    onColorChange(it)
                                    if (isConnected) onSendClientJson(ProtocolCodec.setColor(it))
                                },
                                swatchSize = 24.dp
                            )
                        }
                    }
                }
            }
        }

        if (showCreateDialog) {
            CreateRoomDialog(
                defaultName = "${settings.playerName} Squad",
                onDismiss = { showCreateDialog = false },
                onCreate = { rs ->
                    showCreateDialog = false
                    onSendClientJson(ProtocolCodec.createRoom(rs))
                }
            )
        }
    }
}

@Composable
private fun RoomSummaryCard(
    room: RoomSummaryModel,
    enabled: Boolean,
    onJoin: () -> Unit
) {
    val s = LocalAppStrings.current
    val shape = RoundedCornerShape(3.dp)
    val isPlaying = room.phase == "Playing"
    val phaseColor = when (room.phase) {
        "Playing" -> LiminalColors.HazardOrange
        "Ended" -> LiminalColors.BoneMuted
        else -> LiminalColors.SignalGreen
    }
    val phaseText = when (room.phase) {
        "Playing" -> s.phasePlaying
        "Ended" -> s.phaseEnded
        else -> s.phaseLobby
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(Color(0x90151912))
            .border(1.dp, LiminalColors.HairlineSubtle, shape)
            .padding(horizontal = 10.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        // Code badge
        Column(
            modifier = Modifier
                .width(66.dp)
                .clip(RoundedCornerShape(2.dp))
                .background(LiminalColors.AmberGlow)
                .border(0.8.dp, LiminalColors.AmberDim, RoundedCornerShape(2.dp))
                .padding(vertical = 4.dp),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            Text(
                text = room.code,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 11.sp,
                letterSpacing = 1.sp,
                color = LiminalColors.AmberPhosphor
            )
            Text(
                text = "${room.playerCount}/${room.maxPlayers}",
                fontFamily = MonoFamily,
                fontSize = 9.sp,
                color = LiminalColors.BoneWhite,
                style = TnumStyle
            )
        }

        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    text = room.name,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 12.sp,
                    color = LiminalColors.BoneWhite,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                StatusPill(phaseText, phaseColor)
                if (isPlaying) StatusPill(s.lateJoinBadge, LiminalColors.PhosphorCyan)
            }
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(
                    text = "${s.hostPrefix}: ${room.hostName}",
                    fontFamily = MonoFamily,
                    fontSize = 9.sp,
                    color = LiminalColors.BoneMuted
                )
                StatusPill(
                    if (room.mode == GameModeOpt.ESCAPE_FUSES) s.modeEscape else s.modeEndless,
                    LiminalColors.AmberPhosphor
                )
                StatusPill(
                    diffLabel(s, room.difficulty),
                    diffColor(room.difficulty)
                )
                LevelBadgePill(
                    biomeLock = room.biomeLock,
                    lang = s.lang
                )
            }
        }

        TacticalButton(
            text = s.join,
            accent = if (isPlaying) LiminalColors.PhosphorCyan else LiminalColors.AmberPhosphor,
            enabled = enabled && room.playerCount < room.maxPlayers,
            height = 32.dp,
            fontSize = 10.sp,
            onClick = onJoin
        )
    }
}

@Composable
fun WaitingRoomLobbyScreen(
    room: RoomSnapshotModel,
    myPlayerId: Int,
    myColorIdx: Int,
    rttMs: Int,
    chatFeed: List<ChatEntryModel>,
    onColorChange: (Int) -> Unit,
    onSendClientJson: (String) -> Unit
) {
    val s = LocalAppStrings.current
    val ctx = LocalContext.current
    val me = room.players.firstOrNull { it.id == myPlayerId }
    val isHost = room.hostId == myPlayerId || me?.isHost == true
    val myReady = me?.ready == true

    var chatInput by remember { mutableStateOf("") }
    var draftMode by remember(room.settings.mode) { mutableStateOf(room.settings.mode) }
    var draftDiff by remember(room.settings.difficulty) { mutableStateOf(room.settings.difficulty) }
    var draftBiome by remember(room.settings.biomeLock) { mutableStateOf(room.settings.biomeLock) }
    var draftPublic by remember(room.settings.isPublic) { mutableStateOf(room.settings.isPublic) }
    var draftMax by remember(room.settings.maxPlayers) { mutableIntStateOf(room.settings.maxPlayers) }
    var showLevelPicker by remember { mutableStateOf(false) }

    val combinedChat = if (chatFeed.isNotEmpty()) chatFeed else room.recentChat
    val chatScrollState = rememberLazyListState()
    LaunchedEffect(combinedChat.size) {
        if (combinedChat.isNotEmpty()) chatScrollState.animateScrollToItem(combinedChat.lastIndex)
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    listOf(Color(0xD8080A07), Color(0x9E0B0E0A), Color(0xDC080A07))
                )
            )
    ) {
        CamcorderCornerBrackets()

        Column(
            modifier = Modifier
                .fillMaxSize()
                .safeDrawingPadding()
                .padding(horizontal = 20.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            // Header with copyable room code
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    TacticalButton(
                        text = s.leaveRoom,
                        icon = Icons.AutoMirrored.Rounded.ExitToApp,
                        accent = LiminalColors.EmergencyCrimson,
                        height = 34.dp,
                        fontSize = 10.sp,
                        onClick = { onSendClientJson(ProtocolCodec.leaveRoom()) }
                    )
                    Column {
                        Text(
                            text = room.settings.name.uppercase(),
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 13.sp,
                            letterSpacing = 1.2.sp,
                            color = LiminalColors.BoneWhite
                        )
                        Text(
                            text = "${s.lobbyHeader} · ${room.players.size}/${room.settings.maxPlayers} · ${rttMs}ms",
                            fontFamily = MonoFamily,
                            fontSize = 9.sp,
                            color = LiminalColors.BoneMuted,
                            style = TnumStyle
                        )
                    }
                }

                // Large copyable 6-char room code chip
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(4.dp))
                        .background(LiminalColors.AmberGlow)
                        .border(1.2.dp, LiminalColors.AmberPhosphor, RoundedCornerShape(4.dp))
                        .clickable {
                            copyToClipboard(ctx, room.code, s.copiedToast)
                        }
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Column(horizontalAlignment = Alignment.End) {
                        Text(
                            text = s.roomCodeLabel,
                            fontFamily = MonoFamily,
                            fontSize = 8.sp,
                            letterSpacing = 1.sp,
                            color = LiminalColors.BoneMuted
                        )
                        Text(
                            text = room.code,
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Black,
                            fontSize = 16.sp,
                            letterSpacing = 3.sp,
                            color = LiminalColors.AmberPhosphor
                        )
                    }
                    Icon(
                        imageVector = Icons.Rounded.ContentCopy,
                        contentDescription = s.tapToCopy,
                        tint = LiminalColors.AmberPhosphor,
                        modifier = Modifier.size(16.dp)
                    )
                }
            }

            // Main Split Body
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                // Left: Member List + Visor picker
                TacticalPanel(
                    modifier = Modifier
                        .weight(1.2f)
                        .fillMaxHeight()
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(10.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            Icon(Icons.Rounded.Groups, contentDescription = null, tint = LiminalColors.AmberPhosphor, modifier = Modifier.size(15.dp))
                            Text(
                                text = "${room.players.size}/${room.settings.maxPlayers}",
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 11.sp,
                                color = LiminalColors.AmberPhosphor,
                                style = TnumStyle
                            )
                            Spacer(Modifier.weight(1f))
                            Text(
                                text = if (room.settings.isPublic) s.visPublic else s.visPrivate,
                                fontFamily = MonoFamily,
                                fontSize = 9.sp,
                                color = LiminalColors.BoneMuted
                            )
                        }
                        HazardStripeBar(height = 2.dp)

                        LazyColumn(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f),
                            verticalArrangement = Arrangement.spacedBy(5.dp)
                        ) {
                            items(room.players, key = { it.id }) { player ->
                                MemberCard(
                                    player = player,
                                    isMe = player.id == myPlayerId,
                                    canKick = isHost && player.id != myPlayerId,
                                    onKick = { onSendClientJson(ProtocolCodec.kickPlayer(player.id)) }
                                )
                            }
                        }

                        // Live visor color picker
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(3.dp))
                                .background(Color(0x660B0D09))
                                .padding(horizontal = 8.dp, vertical = 6.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(s.visorLabel, fontFamily = MonoFamily, fontSize = 9.sp, color = LiminalColors.BoneMuted)
                            HazmatColorSwatches(
                                selectedIdx = me?.color?.idx ?: myColorIdx,
                                onSelect = {
                                    onColorChange(it)
                                    onSendClientJson(ProtocolCodec.setColor(it))
                                },
                                swatchSize = 22.dp
                            )
                        }
                    }
                }

                // Right: Settings Card + Real-time Radio Chat
                Column(
                    modifier = Modifier
                        .weight(1.1f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    // Settings panel (editable live by Host!)
                    TacticalPanel(modifier = Modifier.fillMaxWidth()) {
                        Column(
                            modifier = Modifier.padding(10.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(
                                    text = s.roomSettingsCard,
                                    fontFamily = MonoFamily,
                                    fontWeight = FontWeight.Bold,
                                    fontSize = 10.sp,
                                    letterSpacing = 1.sp,
                                    color = LiminalColors.PhosphorCyan
                                )
                                if (isHost) {
                                    TacticalButton(
                                        text = s.applySettings,
                                        icon = Icons.Rounded.Check,
                                        accent = LiminalColors.PhosphorCyan,
                                        height = 24.dp,
                                        fontSize = 9.sp,
                                        onClick = {
                                            onSendClientJson(
                                                ProtocolCodec.updateRoomSettings(
                                                    room.settings.copy(
                                                        mode = draftMode,
                                                        difficulty = draftDiff,
                                                        biomeLock = draftBiome,
                                                        isPublic = draftPublic,
                                                        maxPlayers = draftMax
                                                    )
                                                )
                                            )
                                        }
                                    )
                                } else {
                                    Text(
                                        text = s.hostControlsHint,
                                        fontFamily = MonoFamily,
                                        fontSize = 8.5.sp,
                                        color = LiminalColors.BoneFaint
                                    )
                                }
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                                TacticalChip(s.modeEscape, draftMode == GameModeOpt.ESCAPE_FUSES, { if (isHost) draftMode = GameModeOpt.ESCAPE_FUSES }, enabled = isHost, modifier = Modifier.weight(1f))
                                TacticalChip(s.modeEndless, draftMode == GameModeOpt.ENDLESS, { if (isHost) draftMode = GameModeOpt.ENDLESS }, enabled = isHost, modifier = Modifier.weight(1f))
                                TacticalChip(if (draftPublic) s.visPublic else s.visPrivate, draftPublic, { if (isHost) draftPublic = !draftPublic }, enabled = isHost, accent = LiminalColors.PhosphorCyan, modifier = Modifier.weight(1f))
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                                TacticalChip(s.diffExplorer, draftDiff == DifficultyOpt.EXPLORER, { if (isHost) draftDiff = DifficultyOpt.EXPLORER }, enabled = isHost, accent = LiminalColors.PhosphorCyan, modifier = Modifier.weight(1f))
                                TacticalChip(s.diffNormal, draftDiff == DifficultyOpt.NORMAL, { if (isHost) draftDiff = DifficultyOpt.NORMAL }, enabled = isHost, modifier = Modifier.weight(1f))
                                TacticalChip(s.diffNightmare, draftDiff == DifficultyOpt.NIGHTMARE, { if (isHost) draftDiff = DifficultyOpt.NIGHTMARE }, enabled = isHost, accent = LiminalColors.EmergencyCrimson, modifier = Modifier.weight(1f))
                            }
                            LevelSelectorButton(
                                selected = draftBiome,
                                onClick = { if (isHost) showLevelPicker = true },
                                enabled = isHost,
                                compact = true
                            )
                        }
                    }

                    // Integrated real-time mini chat feed
                    TacticalPanel(
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(8.dp),
                            verticalArrangement = Arrangement.spacedBy(5.dp)
                        ) {
                            Text(
                                text = s.chatHeader,
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 9.5.sp,
                                letterSpacing = 1.sp,
                                color = LiminalColors.AmberPhosphor
                            )
                            LazyColumn(
                                state = chatScrollState,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .weight(1f),
                                verticalArrangement = Arrangement.spacedBy(2.dp)
                            ) {
                                items(combinedChat) { entry ->
                                    Text(
                                        text = if (entry.isSystem) "[SYS] ${entry.text}" else "${entry.senderName}: ${entry.text}",
                                        fontFamily = MonoFamily,
                                        fontSize = 9.5.sp,
                                        lineHeight = 13.sp,
                                        color = if (entry.isSystem) LiminalColors.AmberPhosphor else LiminalColors.BoneWhite
                                    )
                                }
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .height(30.dp)
                                        .clip(RoundedCornerShape(3.dp))
                                        .background(Color(0x99080A07))
                                        .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                                        .padding(horizontal = 8.dp),
                                    contentAlignment = Alignment.CenterStart
                                ) {
                                    if (chatInput.isEmpty()) {
                                        Text(s.chatHint, fontFamily = MonoFamily, fontSize = 9.5.sp, color = LiminalColors.BoneFaint)
                                    }
                                    BasicTextField(
                                        value = chatInput,
                                        onValueChange = { chatInput = it.take(180) },
                                        singleLine = true,
                                        cursorBrush = SolidColor(LiminalColors.AmberPhosphor),
                                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                                        textStyle = TextStyle(fontFamily = MonoFamily, fontSize = 10.sp, color = LiminalColors.BoneWhite),
                                        modifier = Modifier.fillMaxWidth()
                                    )
                                }
                                TacticalButton(
                                    text = s.send,
                                    icon = Icons.AutoMirrored.Rounded.Send,
                                    height = 30.dp,
                                    fontSize = 9.sp,
                                    enabled = chatInput.isNotBlank(),
                                    onClick = {
                                        onSendClientJson(ProtocolCodec.chat(chatInput))
                                        chatInput = ""
                                    }
                                )
                            }
                        }
                    }
                }
            }

            // Bottom Action Bar
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.End,
                verticalAlignment = Alignment.CenterVertically
            ) {
                TacticalButton(
                    text = if (myReady) s.unready else s.setReady,
                    icon = Icons.Rounded.Check,
                    accent = if (myReady) LiminalColors.SignalGreen else LiminalColors.BoneWhite,
                    filled = myReady,
                    height = 40.dp,
                    modifier = Modifier.width(170.dp),
                    onClick = { onSendClientJson(ProtocolCodec.setReady(!myReady)) }
                )
                if (isHost) {
                    Spacer(Modifier.width(10.dp))
                    TacticalButton(
                        text = s.startMatch,
                        icon = Icons.Rounded.PlayArrow,
                        accent = LiminalColors.AmberPhosphor,
                        filled = true,
                        height = 40.dp,
                        modifier = Modifier.width(190.dp),
                        onClick = { onSendClientJson(ProtocolCodec.startMatch()) }
                    )
                }
            }
        }

        if (showLevelPicker && isHost) {
            LevelPickerModal(
                selected = draftBiome,
                onSelect = { draftBiome = it },
                onDismiss = { showLevelPicker = false }
            )
        }
    }
}

@Composable
private fun MemberCard(
    player: PlayerLobbyModel,
    isMe: Boolean,
    canKick: Boolean,
    onKick: () -> Unit
) {
    val s = LocalAppStrings.current
    val shape = RoundedCornerShape(3.dp)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(if (isMe) Color(0x9A20241A) else Color(0x7012150F))
            .border(1.dp, if (isMe) player.color.color.copy(alpha = 0.7f) else LiminalColors.HairlineSubtle, shape)
            .padding(horizontal = 10.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Box(
            modifier = Modifier
                .size(22.dp)
                .clip(RoundedCornerShape(3.dp))
                .background(player.color.color)
                .border(1.dp, Color.Black.copy(alpha = 0.5f), RoundedCornerShape(3.dp))
        )
        Column(modifier = Modifier.weight(1f)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                Text(
                    text = player.name,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 11.5.sp,
                    color = LiminalColors.BoneWhite,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                if (player.isHost) {
                    Icon(Icons.Rounded.Star, contentDescription = s.hostBadge, tint = LiminalColors.AmberPhosphor, modifier = Modifier.size(13.dp))
                    StatusPill(s.hostBadge, LiminalColors.AmberPhosphor)
                }
            }
            Text(
                text = "${player.pingMs} ms",
                fontFamily = MonoFamily,
                fontSize = 8.5.sp,
                color = LiminalColors.BoneFaint,
                style = TnumStyle
            )
        }
        StatusPill(
            text = if (player.ready) s.readyBadge else s.waitingBadge,
            color = if (player.ready) LiminalColors.SignalGreen else LiminalColors.BoneMuted
        )
        if (canKick) {
            Box(
                modifier = Modifier
                    .size(26.dp)
                    .clip(RoundedCornerShape(3.dp))
                    .background(LiminalColors.EmergencyCrimson.copy(alpha = 0.16f))
                    .border(0.8.dp, LiminalColors.EmergencyCrimson.copy(alpha = 0.6f), RoundedCornerShape(3.dp))
                    .clickable(onClick = onKick),
                contentAlignment = Alignment.Center
            ) {
                Icon(Icons.Rounded.PersonRemove, contentDescription = s.kick, tint = LiminalColors.EmergencyCrimson, modifier = Modifier.size(14.dp))
            }
        }
    }
}

@Composable
private fun CreateRoomDialog(
    defaultName: String,
    onDismiss: () -> Unit,
    onCreate: (RoomSettingsModel) -> Unit
) {
    val s = LocalAppStrings.current
    var name by remember { mutableStateOf(defaultName.take(28)) }
    var maxPlayers by remember { mutableIntStateOf(4) }
    var isPublic by remember { mutableStateOf(true) }
    var mode by remember { mutableStateOf(GameModeOpt.ESCAPE_FUSES) }
    var diff by remember { mutableStateOf(DifficultyOpt.NORMAL) }
    var biome by remember { mutableStateOf(BiomeLockOpt.AUTO) }
    var seed by remember { mutableLongStateOf(Random.nextLong(100_000L, 9_999_999_999L)) }
    var seedText by remember { mutableStateOf(seed.toString()) }
    var showLevelPicker by remember { mutableStateOf(false) }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xA6050704))
            .clickable(onClick = onDismiss)
            .padding(20.dp),
        contentAlignment = Alignment.Center
    ) {
        TacticalPanel(
            modifier = Modifier
                .width(560.dp)
                .clickable(enabled = false) {},
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = LiminalColors.AmberPhosphor.copy(alpha = 0.7f)
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(7.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = s.createRoomTitle,
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 14.sp,
                        letterSpacing = 1.4.sp,
                        color = LiminalColors.AmberPhosphor
                    )
                    Icon(
                        imageVector = Icons.Rounded.Close,
                        contentDescription = s.close,
                        tint = LiminalColors.BoneMuted,
                        modifier = Modifier
                            .size(20.dp)
                            .clickable(onClick = onDismiss)
                    )
                }
                HazardStripeBar(height = 3.dp)

                // Room name + Visibility
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Column(modifier = Modifier.weight(1.4f)) {
                        Text(s.roomNameLabel, fontFamily = MonoFamily, fontSize = 9.sp, color = LiminalColors.BoneMuted)
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(34.dp)
                                .clip(RoundedCornerShape(3.dp))
                                .background(Color(0x99080A07))
                                .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                                .padding(horizontal = 8.dp),
                            contentAlignment = Alignment.CenterStart
                        ) {
                            BasicTextField(
                                value = name,
                                onValueChange = { name = it.take(30) },
                                singleLine = true,
                                cursorBrush = SolidColor(LiminalColors.AmberPhosphor),
                                textStyle = TextStyle(fontFamily = MonoFamily, fontSize = 12.sp, color = LiminalColors.BoneWhite),
                                modifier = Modifier.fillMaxWidth()
                            )
                        }
                    }
                    Column(modifier = Modifier.weight(0.9f)) {
                        Text(s.visibilityLabel, fontFamily = MonoFamily, fontSize = 9.sp, color = LiminalColors.BoneMuted)
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            TacticalChip(s.visPublic, isPublic, { isPublic = true }, accent = LiminalColors.SignalGreen, modifier = Modifier.weight(1f))
                            TacticalChip(s.visPrivate, !isPublic, { isPublic = false }, accent = LiminalColors.HazardOrange, modifier = Modifier.weight(1f))
                        }
                    }
                }

                // Max players slider
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Text(
                        text = "${s.maxPlayersLabel}: $maxPlayers",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Bold,
                        fontSize = 10.sp,
                        color = LiminalColors.AmberPhosphor,
                        style = TnumStyle
                    )
                    Slider(
                        value = maxPlayers.toFloat(),
                        onValueChange = { maxPlayers = it.toInt().coerceIn(1, 8) },
                        valueRange = 1f..8f,
                        steps = 6,
                        modifier = Modifier
                            .weight(1f)
                            .height(22.dp),
                        colors = SliderDefaults.colors(
                            thumbColor = LiminalColors.AmberPhosphor,
                            activeTrackColor = LiminalColors.AmberPhosphor
                        )
                    )
                }

                // Mode + Diff
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(modifier = Modifier.weight(1f), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                        TacticalChip(s.modeEscape, mode == GameModeOpt.ESCAPE_FUSES, { mode = GameModeOpt.ESCAPE_FUSES }, modifier = Modifier.weight(1f))
                        TacticalChip(s.modeEndless, mode == GameModeOpt.ENDLESS, { mode = GameModeOpt.ENDLESS }, modifier = Modifier.weight(1f))
                    }
                    Row(modifier = Modifier.weight(1.4f), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                        TacticalChip(s.diffExplorer, diff == DifficultyOpt.EXPLORER, { diff = DifficultyOpt.EXPLORER }, accent = LiminalColors.PhosphorCyan, modifier = Modifier.weight(1f))
                        TacticalChip(s.diffNormal, diff == DifficultyOpt.NORMAL, { diff = DifficultyOpt.NORMAL }, modifier = Modifier.weight(1f))
                        TacticalChip(s.diffNightmare, diff == DifficultyOpt.NIGHTMARE, { diff = DifficultyOpt.NIGHTMARE }, accent = LiminalColors.EmergencyCrimson, modifier = Modifier.weight(1f))
                    }
                }

                // 25 Canonical Levels Selector
                LevelSelectorButton(
                    selected = biome,
                    onClick = { showLevelPicker = true },
                    compact = true
                )

                // Seed
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(34.dp)
                            .clip(RoundedCornerShape(3.dp))
                            .background(Color(0x99080A07))
                            .border(1.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                            .padding(horizontal = 8.dp),
                        contentAlignment = Alignment.CenterStart
                    ) {
                        BasicTextField(
                            value = seedText,
                            onValueChange = { raw ->
                                val f = raw.filter { it.isDigit() }.take(14)
                                seedText = f
                                seed = f.toLongOrNull()?.coerceAtLeast(1L) ?: 1L
                            },
                            singleLine = true,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                            cursorBrush = SolidColor(LiminalColors.AmberPhosphor),
                            textStyle = TextStyle(fontFamily = MonoFamily, fontSize = 11.sp, color = LiminalColors.BoneWhite, fontFeatureSettings = "tnum"),
                            modifier = Modifier.fillMaxWidth()
                        )
                    }
                    TacticalButton(
                        text = s.randomSeed,
                        icon = Icons.Rounded.Shuffle,
                        height = 34.dp,
                        onClick = {
                            val next = Random.nextLong(100_000L, 9_999_999_999L)
                            seed = next
                            seedText = next.toString()
                        }
                    )
                }

                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                    TacticalButton(text = s.cancel, onClick = onDismiss, accent = LiminalColors.BoneMuted, height = 36.dp)
                    Spacer(Modifier.width(8.dp))
                    TacticalButton(
                        text = s.createRoom,
                        icon = Icons.Rounded.Add,
                        filled = true,
                        height = 36.dp,
                        onClick = {
                            onCreate(
                                RoomSettingsModel(
                                    name = name.trim().ifEmpty { "Liminal Squad" },
                                    maxPlayers = maxPlayers,
                                    isPublic = isPublic,
                                    mode = mode,
                                    difficulty = diff,
                                    seed = seed,
                                    biomeLock = biome
                                )
                            )
                        }
                    )
                }
            }
        }

        if (showLevelPicker) {
            LevelPickerModal(
                selected = biome,
                onSelect = { biome = it },
                onDismiss = { showLevelPicker = false }
            )
        }
    }
}

private fun diffLabel(s: AppStrings, d: DifficultyOpt): String = when (d) {
    DifficultyOpt.EXPLORER -> s.diffExplorer
    DifficultyOpt.NORMAL -> s.diffNormal
    DifficultyOpt.NIGHTMARE -> s.diffNightmare
}

private fun diffColor(d: DifficultyOpt): Color = when (d) {
    DifficultyOpt.EXPLORER -> LiminalColors.PhosphorCyan
    DifficultyOpt.NORMAL -> LiminalColors.AmberPhosphor
    DifficultyOpt.NIGHTMARE -> LiminalColors.EmergencyCrimson
}

private fun copyToClipboard(ctx: Context, text: String, toastMsg: String) {
    val cb = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return
    cb.setPrimaryClip(ClipData.newPlainText("room_code", text))
    Toast.makeText(ctx, "$toastMsg: $text", Toast.LENGTH_SHORT).show()
}
