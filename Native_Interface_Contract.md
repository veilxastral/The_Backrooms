# BACKROOMS: LIMINAL — NativeBridge JNI Contract

Package: `com.liminal.backrooms`  
Class: `com.liminal.backrooms.NativeBridge`  
Library: `System.loadLibrary("backrooms")` (`libbackrooms.so` in `arm64-v8a` & `x86_64`)

## External Functions (Kotlin `external fun`)

```kotlin
package com.liminal.backrooms

import android.view.Surface

object NativeBridge {
    init { System.loadLibrary("backrooms") }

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
        biomeLock: Int      // -1 = Auto infinite mix, 0..3 = BiomeId
    )

    /** Connect to authoritative WebSocket server (e.g. "ws://10.0.2.2:8080/ws" or "wss://..."). */
    external fun nativeConnectOnline(serverUrl: String, playerName: String, colorIdx: Int)
    external fun nativeDisconnectOnline()
    external fun nativeReturnToMenu()

    /** Send any ClientMsg JSON (ListRooms, CreateRoom, JoinRoom, LeaveRoom, SetReady, SetColor, UpdateRoomSettings, StartMatch, KickPlayer, ReturnToLobby, Chat). */
    external fun nativeSendClientJson(json: String)

    // Real-time Controls (lock-free atomic/mutex path, zero GC)
    external fun nativeSetMoveInput(moveX: Float, moveZ: Float, sprint: Boolean, crouch: Boolean, interactHeld: Boolean)
    external fun nativeAddLookDelta(deltaYawRad: Float, deltaPitchRad: Float)
    external fun nativeTriggerAction(actionCode: Int)
    // actionCode: 1 = ToggleFlashlight, 2 = DropFlare, 3 = UseAlmond, 4..8 = QuickPing (Danger, Item, Here, GroupUp, Exit)

    // Settings & Cosmetics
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
}
```

## `nativePollStateJson()` Returned JSON Shape

```json
{
  "mode": "menu" | "connecting" | "online_lobby" | "playing" | "ended" | "error",
  "connected": false,
  "player_id": 1,
  "rtt_ms": 0,
  "fps": 60,
  "error_msg": "",
  "room": { /* RoomSnapshot or null */ },
  "rooms": [ /* RoomSummary[] */ ],
  "hud": {
    "x": 27.2,
    "y": 1.66,
    "z": 27.2,
    "yaw": 0.0,
    "chunk_x": 0,
    "chunk_z": 0,
    "biome": 0,
    "biome_name_tr": "SEVİYE 0 · ÇÜRÜK LOBİ",
    "biome_name_en": "LEVEL 0 · THE LOBBY",
    "health": 100.0,
    "stamina": 100.0,
    "sanity": 100.0,
    "battery": 100.0,
    "flashlight_on": true,
    "sprinting": false,
    "crouching": false,
    "downed": false,
    "revive_progress": 0.0,
    "glowsticks": 4,
    "almond_waters": 1,
    "notes_found": 0,
    "distance_m": 0.0,
    "escapes": 0,
    "entity_danger": 0.0,
    "fuses_active": 0,
    "fuses_required": 3,
    "exit_open": false,
    "interact_hint": "",
    "active_note_id": -1,
    "time_sec": 12.4,
    "markers": [
      { "kind": "teammate"|"ping"|"fuse"|"exit"|"entity", "label": "Ali", "x": 30.0, "z": 24.0, "dist": 5.2, "bearing_deg": 42.0, "sub": 0 }
    ]
  },
  "stats": { /* RunStats or null */ },
  "chat_feed": [ /* ChatEntry[] */ ]
}
```
`entity_danger` is `0.0..1.0` for subtle red/VHS distortion pulse on HUD. `active_note_id >= 0` triggers the Note Reader modal when player picks up a LoreNote.
