package com.liminal.backrooms

import android.os.Build
import android.os.Bundle
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.liminal.backrooms.ui.BackroomsLiminalTheme
import com.liminal.backrooms.ui.EndRunScreen
import com.liminal.backrooms.ui.FieldGuideDialog
import com.liminal.backrooms.ui.GameHudScreen
import com.liminal.backrooms.ui.LiminalColors
import com.liminal.backrooms.ui.MainMenuScreen
import com.liminal.backrooms.ui.ProfileHubDialog
import com.liminal.backrooms.ui.ProfileHubTab
import com.liminal.backrooms.ui.ServerBrowserScreen
import com.liminal.backrooms.ui.SettingsDialog
import com.liminal.backrooms.ui.VhsScanlineOverlay
import com.liminal.backrooms.ui.WaitingRoomLobbyScreen
import kotlinx.coroutines.delay

class MainActivity : ComponentActivity() {
    private lateinit var settingsStore: SettingsStore
    private lateinit var profileStore: ProfileStore

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        applyImmersiveMode()

        settingsStore = SettingsStore(applicationContext)
        profileStore = ProfileStore(applicationContext)
        val initialSettings = settingsStore.load()
        val initialProfile = profileStore.load()
        NativeBridge.safeApplySettings(initialSettings)
        NativeBridge.safeApplyCosmetics(
            suitSkinId = initialProfile.equippedSuit.nativeSkinId,
            footprintStyleId = initialProfile.equippedFootprint.nativeStyleId
        )

        setContent {
            var settings by remember { mutableStateOf(initialSettings) }
            var profile by remember { mutableStateOf(initialProfile) }
            var engine by remember { mutableStateOf(EngineState()) }
            var inOnlineBrowser by remember { mutableStateOf(false) }
            var showSettings by remember { mutableStateOf(false) }
            var showGuide by remember { mutableStateOf(false) }
            var profileHubTab by remember { mutableStateOf<ProfileHubTab?>(null) }
            var lastRunReward by remember { mutableStateOf<RunRewardBreakdown?>(null) }

            // Remember last solo run params for instant Play Again
            var lastSoloMode by remember { mutableStateOf(GameModeOpt.ESCAPE_FUSES) }
            var lastSoloDiff by remember { mutableStateOf(DifficultyOpt.NORMAL) }
            var lastSoloSeed by remember { mutableLongStateOf(4815162342L) }
            var lastSoloBiome by remember { mutableStateOf(BiomeLockOpt.AUTO) }

            fun updateSettings(next: GameSettings) {
                settings = next
                settingsStore.save(next)
                NativeBridge.safeApplySettings(next)
            }

            fun updateProfile(next: PlayerProfileState) {
                profile = next
                profileStore.save(next)
                NativeBridge.safeApplyCosmetics(
                    suitSkinId = next.equippedSuit.nativeSkinId,
                    footprintStyleId = next.equippedFootprint.nativeStyleId
                )
            }

            // Poll Rust engine JSON state snapshot at ~20 Hz (non-blocking)
            LaunchedEffect(Unit) {
                while (true) {
                    val raw = NativeBridge.safePollStateJson()
                    if (raw != null) {
                        ProtocolCodec.parseEngineState(raw)?.let { parsed ->
                            engine = parsed
                        }
                    }
                    delay(50L)
                }
            }

            // Award XP, Almond Credits (BP), and Season XP once per unique finished match
            LaunchedEffect(engine.mode, engine.stats) {
                if (engine.mode == "ended" && engine.stats != null) {
                    val st = engine.stats!!
                    val sig = ProgressionCalculator.signatureFor(st)
                    if (sig != profile.lastProcessedRunSignature) {
                        val reward = ProgressionCalculator.computeRunReward(st, profile.totalXp)
                        lastRunReward = reward
                        val nextProfile = profile.copy(
                            totalXp = profile.totalXp + reward.xpEarned,
                            seasonXp = profile.seasonXp + reward.seasonXpEarned,
                            almondCredits = profile.almondCredits + reward.bpEarned,
                            runsCompleted = profile.runsCompleted + 1,
                            escapes = profile.escapes + if (reward.escaped) 1 else 0,
                            totalDistanceM = profile.totalDistanceM + st.maxDistanceM.coerceAtLeast(0f),
                            totalFuses = profile.totalFuses + st.fusesActivated.coerceAtLeast(0),
                            totalNotes = profile.totalNotes + st.notesFound.coerceAtLeast(0),
                            totalRevives = profile.totalRevives + st.revives.coerceAtLeast(0),
                            lastProcessedRunSignature = sig
                        )
                        updateProfile(nextProfile)
                    }
                } else if (engine.mode == "playing") {
                    lastRunReward = null
                }
            }

            CompositionLocalProvider(LocalAppStrings provides Strings.forLang(settings.lang)) {
                BackroomsLiminalTheme {
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(LiminalColors.ObsidianDeep)
                    ) {
                        // Layer 0: Always-alive 3D Backrooms SurfaceView (drifts behind Menu & Lobby!)
                        AndroidView(
                            modifier = Modifier.fillMaxSize(),
                            factory = { ctx ->
                                SurfaceView(ctx).apply {
                                    keepScreenOn = true
                                    holder.addCallback(object : SurfaceHolder.Callback {
                                        override fun surfaceCreated(holder: SurfaceHolder) {
                                            NativeBridge.safeOnSurfaceCreated(holder.surface)
                                        }

                                        override fun surfaceChanged(
                                            holder: SurfaceHolder,
                                            format: Int,
                                            width: Int,
                                            height: Int
                                        ) {
                                            NativeBridge.safeOnSurfaceChanged(width, height)
                                        }

                                        override fun surfaceDestroyed(holder: SurfaceHolder) {
                                            NativeBridge.safeOnSurfaceDestroyed()
                                        }
                                    })
                                }
                            }
                        )

                        // Layer 1: Active Screen State Router
                        when {
                            engine.mode == "playing" -> {
                                GameHudScreen(
                                    engine = engine,
                                    settings = settings,
                                    onOpenSettings = { showSettings = true },
                                    onReturnToLobby = {
                                        NativeBridge.safeSendClientJson(ProtocolCodec.returnToLobby())
                                    },
                                    onReturnToMenu = {
                                        inOnlineBrowser = false
                                        NativeBridge.safeDisconnectOnline()
                                        NativeBridge.safeReturnToMenu()
                                    },
                                    onSendClientJson = { json -> NativeBridge.safeSendClientJson(json) }
                                )
                            }

                            engine.mode == "ended" -> {
                                EndRunScreen(
                                    stats = engine.stats,
                                    isOnline = engine.room != null,
                                    reward = lastRunReward,
                                    onPlayAgain = {
                                        NativeBridge.safeStartSolo(
                                            playerName = settings.playerName.trim().ifEmpty { "ASYNC-07" },
                                            colorIdx = settings.colorIdx,
                                            modeIdx = lastSoloMode.idx,
                                            difficultyIdx = lastSoloDiff.idx,
                                            seed = lastSoloSeed,
                                            biomeLock = lastSoloBiome.idx
                                        )
                                    },
                                    onReturnLobby = {
                                        NativeBridge.safeSendClientJson(ProtocolCodec.returnToLobby())
                                    },
                                    onReturnMenu = {
                                        inOnlineBrowser = false
                                        NativeBridge.safeDisconnectOnline()
                                        NativeBridge.safeReturnToMenu()
                                    }
                                )
                            }

                            engine.mode == "online_lobby" && engine.room != null -> {
                                WaitingRoomLobbyScreen(
                                    room = engine.room!!,
                                    myPlayerId = engine.playerId,
                                    myColorIdx = settings.colorIdx,
                                    rttMs = engine.rttMs,
                                    chatFeed = engine.chatFeed,
                                    onColorChange = { updateSettings(settings.copy(colorIdx = it)) },
                                    onSendClientJson = { json -> NativeBridge.safeSendClientJson(json) }
                                )
                            }

                            inOnlineBrowser || engine.mode == "connecting" || engine.mode == "online_lobby" -> {
                                ServerBrowserScreen(
                                    engine = engine,
                                    settings = settings,
                                    onServerUrlChange = { updateSettings(settings.copy(serverUrl = it)) },
                                    onColorChange = { updateSettings(settings.copy(colorIdx = it)) },
                                    onConnect = { url ->
                                        NativeBridge.safeConnectOnline(
                                            serverUrl = url,
                                            playerName = settings.playerName.trim().ifEmpty { "ASYNC-07" },
                                            colorIdx = settings.colorIdx
                                        )
                                    },
                                    onDisconnect = { NativeBridge.safeDisconnectOnline() },
                                    onSendClientJson = { json -> NativeBridge.safeSendClientJson(json) },
                                    onBackToMenu = {
                                        inOnlineBrowser = false
                                        NativeBridge.safeDisconnectOnline()
                                        NativeBridge.safeReturnToMenu()
                                    }
                                )
                            }

                            else -> {
                                MainMenuScreen(
                                    settings = settings,
                                    profile = profile,
                                    onNameChange = { updateSettings(settings.copy(playerName = it)) },
                                    onColorChange = { updateSettings(settings.copy(colorIdx = it)) },
                                    onLangChange = { updateSettings(settings.copy(lang = it)) },
                                    onStartSolo = { mode, diff, seed, biome ->
                                        lastSoloMode = mode
                                        lastSoloDiff = diff
                                        lastSoloSeed = seed
                                        lastSoloBiome = biome
                                        NativeBridge.safeStartSolo(
                                            playerName = settings.playerName.trim().ifEmpty { "ASYNC-07" },
                                            colorIdx = settings.colorIdx,
                                            modeIdx = mode.idx,
                                            difficultyIdx = diff.idx,
                                            seed = seed,
                                            biomeLock = biome.idx
                                        )
                                    },
                                    onOpenOnline = { inOnlineBrowser = true },
                                    onOpenSettings = { showSettings = true },
                                    onOpenGuide = { showGuide = true },
                                    onOpenProfileHub = { tab -> profileHubTab = tab }
                                )
                            }
                        }

                        // Layer 2: Non-blocking VHS scanline & optical corner vignette film
                        VhsScanlineOverlay(enabled = settings.vhsFxEnabled)

                        // Layer 3: Global Modals (Settings, Field Guide, Profile/Shop/Wardrobe/Battle Pass)
                        if (showSettings) {
                            SettingsDialog(
                                initial = settings,
                                onApply = ::updateSettings,
                                onDismiss = { showSettings = false }
                            )
                        }
                        if (showGuide) {
                            FieldGuideDialog(onDismiss = { showGuide = false })
                        }
                        profileHubTab?.let { tab ->
                            ProfileHubDialog(
                                initialTab = tab,
                                profile = profile,
                                playerCallsign = settings.playerName.trim().ifEmpty { "ASYNC-07" },
                                lang = settings.lang,
                                onUpdateProfile = ::updateProfile,
                                onApplyCallsign = { nextName -> updateSettings(settings.copy(playerName = nextName)) },
                                onResetLocalProfile = {
                                    val fresh = profileStore.resetAll()
                                    updateProfile(fresh)
                                },
                                onDismiss = { profileHubTab = null }
                            )
                        }
                    }
                }
            }
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) applyImmersiveMode()
    }

    override fun onResume() {
        super.onResume()
        applyImmersiveMode()
        NativeBridge.safeOnResume()
    }

    override fun onPause() {
        NativeBridge.safeOnPause()
        super.onPause()
    }

    override fun onDestroy() {
        NativeBridge.safeOnDestroy()
        super.onDestroy()
    }

    private fun applyImmersiveMode() {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            val lp = window.attributes
            lp.layoutInDisplayCutoutMode =
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
                } else {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
                }
            window.attributes = lp
        }
        val controller = WindowInsetsControllerCompat(window, window.decorView)
        controller.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        controller.hide(WindowInsetsCompat.Type.systemBars())
    }
}
