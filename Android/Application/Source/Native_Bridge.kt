package com.liminal.backrooms

import android.view.Surface

/**
 * Exact JNI contract matching JNI_CONTRACT.md and libbackrooms.so.
 * Do not rename methods or alter parameter signatures.
 */
object NativeBridge {
    @Volatile
    var isLoaded: Boolean = false
        private set

    init {
        isLoaded = try {
            System.loadLibrary("backrooms")
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    // Surface & Lifecycle
    external fun nativeOnSurfaceCreated(surface: Surface)
    external fun nativeOnSurfaceChanged(width: Int, height: Int)
    external fun nativeOnSurfaceDestroyed()
    external fun nativeOnResume()
    external fun nativeOnPause()
    external fun nativeOnDestroy()

    // Mode & Networking Commands
    /** Start immediate Solo/Local authoritative match (in-process backrooms-core). */
    external fun nativeStartSolo(
        playerName: String,
        colorIdx: Int,
        modeIdx: Int,       // 0 = Endless, 1 = EscapeFuses
        difficultyIdx: Int, // 0 = Explorer, 1 = Normal, 2 = Nightmare
        seed: Long,
        biomeLock: Int      // -1 = Auto infinite mix, 0..24 = BiomeId
    )

    /** Connect to authoritative WebSocket server (e.g. "ws://10.0.2.2:8080/ws" or "wss://..."). */
    external fun nativeConnectOnline(serverUrl: String, playerName: String, colorIdx: Int)
    external fun nativeDisconnectOnline()
    external fun nativeReturnToMenu()

    /** Send any ClientMsg JSON (ListRooms, CreateRoom, JoinRoom, LeaveRoom, SetReady, SetColor, UpdateRoomSettings, StartMatch, KickPlayer, ReturnToLobby, Chat). */
    external fun nativeSendClientJson(json: String)

    // Real-time Controls (lock-free atomic/mutex path, zero GC)
    external fun nativeSetMoveInput(
        moveX: Float,
        moveZ: Float,
        sprint: Boolean,
        crouch: Boolean,
        interactHeld: Boolean
    )

    external fun nativeAddLookDelta(deltaYawRad: Float, deltaPitchRad: Float)
    external fun nativeTriggerAction(actionCode: Int)
    // actionCode: 1 = ToggleFlashlight, 2 = DropFlare, 3 = UseAlmond,
    //             4..8 = QuickPing (Danger, Item, Here, GroupUp, Exit), 9 = Jump

    // Settings
    external fun nativeApplySettings(
        qualityLevel: Int,   // 0=Low, 1=Medium, 2=High, 3=Ultra
        vhsFxEnabled: Boolean,
        fovDeg: Float,       // 60..95
        masterVol: Float,    // 0..1
        ambienceVol: Float,  // 0..1
        sfxVol: Float,       // 0..1
        invertY: Boolean,
        touchSens: Float
    )

    /** Apply local cosmetic Hazmat suit skin (0..7) and floor footprint trail style (0..5). */
    external fun nativeApplyCosmetics(suitSkinId: Int, footprintStyleId: Int)

    /** Poll latest JSON state snapshot from Rust engine (called at ~20 Hz by Compose loop). Never blocks. */
    external fun nativePollStateJson(): String

    // Action codes matching JNI_CONTRACT.md
    const val ACTION_TOGGLE_FLASHLIGHT = 1
    const val ACTION_DROP_FLARE = 2
    const val ACTION_USE_ALMOND = 3
    const val ACTION_PING_DANGER = 4
    const val ACTION_PING_ITEM = 5
    const val ACTION_PING_HERE = 6
    const val ACTION_PING_GROUP_UP = 7
    const val ACTION_PING_EXIT = 8
    const val ACTION_JUMP = 9

    // Safe wrappers used by Compose/Lifecycle so UI gracefully survives missing .so during previews/tools
    fun safeOnSurfaceCreated(surface: Surface) { if (isLoaded) nativeOnSurfaceCreated(surface) }
    fun safeOnSurfaceChanged(width: Int, height: Int) { if (isLoaded) nativeOnSurfaceChanged(width, height) }
    fun safeOnSurfaceDestroyed() { if (isLoaded) nativeOnSurfaceDestroyed() }
    fun safeOnResume() { if (isLoaded) nativeOnResume() }
    fun safeOnPause() { if (isLoaded) nativeOnPause() }
    fun safeOnDestroy() { if (isLoaded) nativeOnDestroy() }

    fun safeStartSolo(
        playerName: String,
        colorIdx: Int,
        modeIdx: Int,
        difficultyIdx: Int,
        seed: Long,
        biomeLock: Int
    ) {
        if (isLoaded) nativeStartSolo(playerName, colorIdx, modeIdx, difficultyIdx, seed, biomeLock)
    }

    fun safeConnectOnline(serverUrl: String, playerName: String, colorIdx: Int) {
        if (isLoaded) nativeConnectOnline(serverUrl, playerName, colorIdx)
    }

    fun safeDisconnectOnline() { if (isLoaded) nativeDisconnectOnline() }
    fun safeReturnToMenu() { if (isLoaded) nativeReturnToMenu() }
    fun safeSendClientJson(json: String) { if (isLoaded) nativeSendClientJson(json) }

    fun safeSetMoveInput(
        moveX: Float,
        moveZ: Float,
        sprint: Boolean,
        crouch: Boolean,
        interactHeld: Boolean
    ) {
        if (isLoaded) nativeSetMoveInput(moveX, moveZ, sprint, crouch, interactHeld)
    }

    fun safeAddLookDelta(deltaYawRad: Float, deltaPitchRad: Float) {
        if (isLoaded) nativeAddLookDelta(deltaYawRad, deltaPitchRad)
    }

    fun safeTriggerAction(actionCode: Int) {
        if (isLoaded) nativeTriggerAction(actionCode)
    }

    fun safeApplySettings(settings: GameSettings) {
        if (isLoaded) {
            nativeApplySettings(
                qualityLevel = settings.qualityLevel,
                vhsFxEnabled = settings.vhsFxEnabled,
                fovDeg = settings.fovDeg,
                masterVol = settings.masterVol,
                ambienceVol = settings.ambienceVol,
                sfxVol = settings.sfxVol,
                invertY = settings.invertY,
                touchSens = settings.touchSens
            )
        }
    }

    fun safeApplyCosmetics(suitSkinId: Int, footprintStyleId: Int) {
        if (isLoaded) {
            try {
                nativeApplyCosmetics(suitSkinId, footprintStyleId)
            } catch (_: UnsatisfiedLinkError) {
                // Gracefully ignored if running against an older native binary
            }
        }
    }

    fun safePollStateJson(): String? {
        return if (isLoaded) {
            try { nativePollStateJson() } catch (_: Throwable) { null }
        } else {
            null
        }
    }
}
