package com.liminal.backrooms

import androidx.compose.ui.graphics.Color
import org.json.JSONArray
import org.json.JSONObject

enum class AppLang { TR, EN }

enum class HazmatSwatch(
    val idx: Int,
    val wireName: String,
    val color: Color,
    val accentBorder: Color
) {
    HAZARD_YELLOW(0, "HazardYellow", Color(0xFFEBC729), Color(0xFFFFE77A)),
    SAFETY_ORANGE(1, "SafetyOrange", Color(0xFFED6B24), Color(0xFFFFA56D)),
    BIO_WHITE(2, "BioWhite", Color(0xFFD9DED6), Color(0xFFFFFFFF)),
    SLATE_STEEL(3, "SlateSteel", Color(0xFF758A9E), Color(0xFFAAC0D4)),
    FIELD_OLIVE(4, "FieldOlive", Color(0xFF738A57), Color(0xFFA7C284)),
    DEEP_TEAL(5, "DeepTeal", Color(0xFF2EA8AD), Color(0xFF6EE7F0));

    companion object {
        fun fromIdx(idx: Int): HazmatSwatch = entries.getOrElse(((idx % 6) + 6) % 6) { HAZARD_YELLOW }
        fun fromWire(name: String?): HazmatSwatch =
            entries.firstOrNull { it.wireName == name } ?: HAZARD_YELLOW
    }
}

enum class GameModeOpt(val idx: Int, val wireName: String) {
    ENDLESS(0, "Endless"),
    ESCAPE_FUSES(1, "EscapeFuses");

    companion object {
        fun fromIdx(idx: Int): GameModeOpt = if (idx == 1) ESCAPE_FUSES else ENDLESS
        fun fromWire(name: String?): GameModeOpt = if (name == "EscapeFuses") ESCAPE_FUSES else ENDLESS
    }
}

enum class DifficultyOpt(val idx: Int, val wireName: String) {
    EXPLORER(0, "Explorer"),
    NORMAL(1, "Normal"),
    NIGHTMARE(2, "Nightmare");

    companion object {
        fun fromIdx(idx: Int): DifficultyOpt = when (idx) {
            0 -> EXPLORER
            2 -> NIGHTMARE
            else -> NORMAL
        }
        fun fromWire(name: String?): DifficultyOpt = when (name) {
            "Explorer" -> EXPLORER
            "Nightmare" -> NIGHTMARE
            else -> NORMAL
        }
    }
}

enum class BiomeLockOpt(val idx: Int, val wireName: String?) {
    AUTO(-1, null),
    LEVEL_0(0, "Level0Lobby"),
    LEVEL_1(1, "Level1Habitable"),
    LEVEL_2(2, "Level2PipeDreams"),
    POOLROOMS(3, "Poolrooms"),
    LEVEL_3(4, "Level3Electrical"),
    LEVEL_4(5, "Level4Office"),
    LEVEL_5(6, "Level5Hotel"),
    LEVEL_6(7, "Level6LightsOut"),
    LEVEL_7(8, "Level7Thalassophobia"),
    LEVEL_8(9, "Level8Caves"),
    LEVEL_9(10, "Level9Suburbs"),
    LEVEL_10(11, "Level10Wheatfield"),
    LEVEL_11(12, "Level11City"),
    LEVEL_14(13, "Level14Paradise"),
    LEVEL_18(14, "Level18Memories"),
    LEVEL_52(15, "Level52School"),
    LEVEL_69(16, "Level69RoadTrip"),
    LEVEL_94(17, "Level94Motion"),
    LEVEL_97(18, "Level97Lighthouse"),
    LEVEL_188(19, "Level188Courtyard"),
    LEVEL_906(20, "Level906Archive"),
    LEVEL_FUN(21, "LevelFun"),
    LEVEL_RUN(22, "LevelRun"),
    LEVEL_THE_END(23, "LevelTheEnd"),
    LEVEL_3999(24, "Level3999Arcade");

    val levelInfo: LevelInfo?
        get() = if (idx >= 0) LevelCatalog.get(idx) else null

    companion object {
        fun fromIdx(idx: Int): BiomeLockOpt = entries.firstOrNull { it.idx == idx } ?: AUTO
        fun fromWire(name: String?): BiomeLockOpt =
            if (name.isNullOrEmpty() || name == "null") AUTO
            else entries.firstOrNull { it.wireName == name } ?: AUTO
    }
}

data class GameSettings(
    val qualityLevel: Int = 2,      // 0=Low, 1=Medium, 2=High, 3=Ultra
    val vhsFxEnabled: Boolean = true,
    val fovDeg: Float = 75f,        // 60..95
    val masterVol: Float = 0.85f,   // 0..1
    val ambienceVol: Float = 0.80f, // 0..1
    val sfxVol: Float = 0.90f,      // 0..1
    val invertY: Boolean = false,
    val touchSens: Float = 1.0f,    // 0.35..2.5
    val showFps: Boolean = true,
    val lang: AppLang = AppLang.TR,
    val playerName: String = "ASYNC-07",
    val colorIdx: Int = 0,
    val serverUrl: String = "wss://backrooms.eaquel.blahaj.tr/ws"
)

data class RoomSettingsModel(
    val name: String = "Liminal Squad",
    val maxPlayers: Int = 4,
    val isPublic: Boolean = true,
    val mode: GameModeOpt = GameModeOpt.ESCAPE_FUSES,
    val difficulty: DifficultyOpt = DifficultyOpt.NORMAL,
    val seed: Long = 4815162342L,
    val biomeLock: BiomeLockOpt = BiomeLockOpt.AUTO
)

data class RoomSummaryModel(
    val code: String,
    val name: String,
    val hostName: String,
    val playerCount: Int,
    val maxPlayers: Int,
    val phase: String, // "Lobby" | "Playing" | "Ended"
    val mode: GameModeOpt,
    val difficulty: DifficultyOpt,
    val seed: Long,
    val biomeLock: BiomeLockOpt
)

data class PlayerLobbyModel(
    val id: Int,
    val name: String,
    val color: HazmatSwatch,
    val ready: Boolean,
    val isHost: Boolean,
    val pingMs: Int,
    val connected: Boolean
)

data class ChatEntryModel(
    val senderId: Int,
    val senderName: String,
    val text: String,
    val isSystem: Boolean,
    val tsMs: Long
)

data class RoomSnapshotModel(
    val code: String,
    val hostId: Int,
    val phase: String,
    val settings: RoomSettingsModel,
    val players: List<PlayerLobbyModel>,
    val recentChat: List<ChatEntryModel>
)

data class HudMarker(
    val kind: String, // "teammate" | "ping" | "fuse" | "exit" | "entity"
    val label: String,
    val x: Float,
    val z: Float,
    val dist: Float,
    val bearingDeg: Float,
    val sub: Int
)

data class HudSnapshot(
    val x: Float = 27.2f,
    val y: Float = 1.66f,
    val z: Float = 27.2f,
    val yaw: Float = 0f,
    val chunkX: Int = 0,
    val chunkZ: Int = 0,
    val biome: Int = 0,
    val biomeNameTr: String = "SEVİYE 0 · ÇÜRÜK LOBİ",
    val biomeNameEn: String = "LEVEL 0 · THE LOBBY",
    val health: Float = 100f,
    val stamina: Float = 100f,
    val sanity: Float = 100f,
    val battery: Float = 100f,
    val flashlightOn: Boolean = true,
    val sprinting: Boolean = false,
    val crouching: Boolean = false,
    val airborne: Boolean = false,
    val crouchBlend: Float = 0f,
    val landDip: Float = 0f,
    val transitionFx: Float = 0f,
    val downed: Boolean = false,
    val reviveProgress: Float = 0f,
    val glowsticks: Int = 4,
    val almondWaters: Int = 1,
    val notesFound: Int = 0,
    val distanceM: Float = 0f,
    val escapes: Int = 0,
    val entityDanger: Float = 0f,
    val fusesActive: Int = 0,
    val fusesRequired: Int = 3,
    val exitOpen: Boolean = false,
    val interactHint: String = "",
    val activeNoteId: Int = -1,
    val timeSec: Float = 0f,
    val markers: List<HudMarker> = emptyList()
)

data class RunStatsModel(
    val elapsedSec: Float = 0f,
    val maxDistanceM: Float = 0f,
    val escapes: Int = 0,
    val fusesActivated: Int = 0,
    val notesFound: Int = 0,
    val revives: Int = 0,
    val reason: String = ""
)

data class EngineState(
    val mode: String = "menu", // "menu"|"connecting"|"online_lobby"|"playing"|"ended"|"error"
    val connected: Boolean = false,
    val playerId: Int = 1,
    val rttMs: Int = 0,
    val fps: Int = 60,
    val errorMsg: String = "",
    val room: RoomSnapshotModel? = null,
    val rooms: List<RoomSummaryModel> = emptyList(),
    val hud: HudSnapshot = HudSnapshot(),
    val stats: RunStatsModel? = null,
    val chatFeed: List<ChatEntryModel> = emptyList()
)

object ProtocolCodec {
    fun parseEngineState(rawJson: String?): EngineState? {
        if (rawJson.isNullOrBlank()) return null
        return try {
            val obj = JSONObject(rawJson)
            EngineState(
                mode = obj.optString("mode", "menu"),
                connected = obj.optBoolean("connected", false),
                playerId = obj.optInt("player_id", 1),
                rttMs = obj.optInt("rtt_ms", 0),
                fps = obj.optInt("fps", 60),
                errorMsg = obj.optString("error_msg", ""),
                room = obj.optJSONObject("room")?.let(::parseRoomSnapshot),
                rooms = parseRoomSummaries(obj.optJSONArray("rooms")),
                hud = obj.optJSONObject("hud")?.let(::parseHud) ?: HudSnapshot(),
                stats = obj.optJSONObject("stats")?.let(::parseStats),
                chatFeed = parseChatList(obj.optJSONArray("chat_feed"))
            )
        } catch (_: Throwable) {
            null
        }
    }

    private fun parseSeed(obj: JSONObject, key: String, fallback: Long = 4815162342L): Long {
        if (!obj.has(key) || obj.isNull(key)) return fallback
        return try {
            obj.getLong(key)
        } catch (_: Throwable) {
            try {
                obj.optString(key).toLongOrNull() ?: obj.optDouble(key, fallback.toDouble()).toLong()
            } catch (_: Throwable) {
                fallback
            }
        }
    }

    private fun parseBiomeOpt(obj: JSONObject, key: String): BiomeLockOpt {
        if (!obj.has(key) || obj.isNull(key)) return BiomeLockOpt.AUTO
        val raw = obj.opt(key)
        return when (raw) {
            is Number -> BiomeLockOpt.fromIdx(raw.toInt())
            is String -> BiomeLockOpt.fromWire(raw)
            else -> BiomeLockOpt.AUTO
        }
    }

    private fun parseRoomSettings(obj: JSONObject): RoomSettingsModel = RoomSettingsModel(
        name = obj.optString("name", "Liminal Squad"),
        maxPlayers = obj.optInt("max_players", 4).coerceIn(1, 8),
        isPublic = obj.optBoolean("is_public", true),
        mode = GameModeOpt.fromWire(obj.optString("mode")),
        difficulty = DifficultyOpt.fromWire(obj.optString("difficulty")),
        seed = parseSeed(obj, "seed"),
        biomeLock = parseBiomeOpt(obj, "biome_lock")
    )

    private fun parseRoomSnapshot(obj: JSONObject): RoomSnapshotModel {
        val playersArr = obj.optJSONArray("players") ?: JSONArray()
        val players = buildList {
            for (i in 0 until playersArr.length()) {
                val p = playersArr.optJSONObject(i) ?: continue
                add(
                    PlayerLobbyModel(
                        id = p.optInt("id", i),
                        name = p.optString("name", "Explorer"),
                        color = HazmatSwatch.fromWire(p.optString("color")),
                        ready = p.optBoolean("ready", false),
                        isHost = p.optBoolean("is_host", false),
                        pingMs = p.optInt("ping_ms", 0),
                        connected = p.optBoolean("connected", true)
                    )
                )
            }
        }
        return RoomSnapshotModel(
            code = obj.optString("code", ""),
            hostId = obj.optInt("host_id", 0),
            phase = obj.optString("phase", "Lobby"),
            settings = obj.optJSONObject("settings")?.let(::parseRoomSettings) ?: RoomSettingsModel(),
            players = players,
            recentChat = parseChatList(obj.optJSONArray("recent_chat"))
        )
    }

    private fun parseRoomSummaries(arr: JSONArray?): List<RoomSummaryModel> {
        if (arr == null) return emptyList()
        return buildList {
            for (i in 0 until arr.length()) {
                val r = arr.optJSONObject(i) ?: continue
                add(
                    RoomSummaryModel(
                        code = r.optString("code", ""),
                        name = r.optString("name", "Liminal Room"),
                        hostName = r.optString("host_name", "?"),
                        playerCount = r.optInt("player_count", 1),
                        maxPlayers = r.optInt("max_players", 4),
                        phase = r.optString("phase", "Lobby"),
                        mode = GameModeOpt.fromWire(r.optString("mode")),
                        difficulty = DifficultyOpt.fromWire(r.optString("difficulty")),
                        seed = parseSeed(r, "seed"),
                        biomeLock = parseBiomeOpt(r, "biome_lock")
                    )
                )
            }
        }
    }

    private fun parseChatList(arr: JSONArray?): List<ChatEntryModel> {
        if (arr == null) return emptyList()
        return buildList {
            for (i in 0 until arr.length()) {
                val c = arr.optJSONObject(i) ?: continue
                add(
                    ChatEntryModel(
                        senderId = c.optInt("sender_id", 0),
                        senderName = c.optString("sender_name", "SYSTEM"),
                        text = c.optString("text", ""),
                        isSystem = c.optBoolean("is_system", false),
                        tsMs = c.optLong("ts_ms", 0L)
                    )
                )
            }
        }
    }

    private fun parseHud(obj: JSONObject): HudSnapshot {
        val mArr = obj.optJSONArray("markers") ?: JSONArray()
        val markers = buildList {
            for (i in 0 until mArr.length()) {
                val m = mArr.optJSONObject(i) ?: continue
                add(
                    HudMarker(
                        kind = m.optString("kind", "ping"),
                        label = m.optString("label", ""),
                        x = m.optDouble("x", 0.0).toFloat(),
                        z = m.optDouble("z", 0.0).toFloat(),
                        dist = m.optDouble("dist", 0.0).toFloat(),
                        bearingDeg = m.optDouble("bearing_deg", 0.0).toFloat(),
                        sub = m.optInt("sub", 0)
                    )
                )
            }
        }
        return HudSnapshot(
            x = obj.optDouble("x", 27.2).toFloat(),
            y = obj.optDouble("y", 1.66).toFloat(),
            z = obj.optDouble("z", 27.2).toFloat(),
            yaw = obj.optDouble("yaw", 0.0).toFloat(),
            chunkX = obj.optInt("chunk_x", 0),
            chunkZ = obj.optInt("chunk_z", 0),
            biome = obj.optInt("biome", 0),
            biomeNameTr = obj.optString("biome_name_tr", "SEVİYE 0 · ÇÜRÜK LOBİ"),
            biomeNameEn = obj.optString("biome_name_en", "LEVEL 0 · THE LOBBY"),
            health = obj.optDouble("health", 100.0).toFloat().coerceIn(0f, 100f),
            stamina = obj.optDouble("stamina", 100.0).toFloat().coerceIn(0f, 100f),
            sanity = obj.optDouble("sanity", 100.0).toFloat().coerceIn(0f, 100f),
            battery = obj.optDouble("battery", 100.0).toFloat().coerceIn(0f, 100f),
            flashlightOn = obj.optBoolean("flashlight_on", true),
            sprinting = obj.optBoolean("sprinting", false),
            crouching = obj.optBoolean("crouching", false),
            airborne = obj.optBoolean("airborne", false),
            crouchBlend = obj.optDouble("crouch_blend", 0.0).toFloat().coerceIn(0f, 1f),
            landDip = obj.optDouble("land_dip", 0.0).toFloat().coerceIn(0f, 1f),
            transitionFx = obj.optDouble("transition_fx", 0.0).toFloat().coerceIn(0f, 1f),
            downed = obj.optBoolean("downed", false),
            reviveProgress = obj.optDouble("revive_progress", 0.0).toFloat().coerceIn(0f, 1f),
            glowsticks = obj.optInt("glowsticks", 0),
            almondWaters = obj.optInt("almond_waters", 0),
            notesFound = obj.optInt("notes_found", 0),
            distanceM = obj.optDouble("distance_m", 0.0).toFloat(),
            escapes = obj.optInt("escapes", 0),
            entityDanger = obj.optDouble("entity_danger", 0.0).toFloat().coerceIn(0f, 1f),
            fusesActive = obj.optInt("fuses_active", 0),
            fusesRequired = obj.optInt("fuses_required", 3).coerceAtLeast(1),
            exitOpen = obj.optBoolean("exit_open", false),
            interactHint = obj.optString("interact_hint", ""),
            activeNoteId = obj.optInt("active_note_id", -1),
            timeSec = obj.optDouble("time_sec", 0.0).toFloat(),
            markers = markers
        )
    }

    private fun parseStats(obj: JSONObject): RunStatsModel = RunStatsModel(
        elapsedSec = obj.optDouble("elapsed_sec", 0.0).toFloat(),
        maxDistanceM = obj.optDouble("max_distance_m", 0.0).toFloat(),
        escapes = obj.optInt("escapes", 0),
        fusesActivated = obj.optInt("fuses_activated", 0),
        notesFound = obj.optInt("notes_found", 0),
        revives = obj.optInt("revives", 0),
        reason = obj.optString("reason", "")
    )

    // ClientMsg encoders matching serde(tag = "type") in crates/backrooms-core/src/proto.rs
    private fun encodeRoomSettings(s: RoomSettingsModel): JSONObject = JSONObject().apply {
        put("name", s.name.trim().ifEmpty { "Liminal Squad" }.take(32))
        put("max_players", s.maxPlayers.coerceIn(1, 8))
        put("is_public", s.isPublic)
        put("mode", s.mode.wireName)
        put("difficulty", s.difficulty.wireName)
        put("seed", s.seed.coerceAtLeast(1L))
        if (s.biomeLock.wireName == null) put("biome_lock", JSONObject.NULL)
        else put("biome_lock", s.biomeLock.wireName)
    }

    fun listRooms(): String = JSONObject().put("type", "ListRooms").toString()

    fun createRoom(settings: RoomSettingsModel): String = JSONObject()
        .put("type", "CreateRoom")
        .put("settings", encodeRoomSettings(settings))
        .toString()

    fun joinRoom(code: String): String = JSONObject()
        .put("type", "JoinRoom")
        .put("code", code.trim().uppercase().take(8))
        .toString()

    fun leaveRoom(): String = JSONObject().put("type", "LeaveRoom").toString()

    fun setReady(ready: Boolean): String = JSONObject()
        .put("type", "SetReady")
        .put("ready", ready)
        .toString()

    fun setColor(colorIdx: Int): String = JSONObject()
        .put("type", "SetColor")
        .put("color", HazmatSwatch.fromIdx(colorIdx).wireName)
        .toString()

    fun updateRoomSettings(settings: RoomSettingsModel): String = JSONObject()
        .put("type", "UpdateRoomSettings")
        .put("settings", encodeRoomSettings(settings))
        .toString()

    fun startMatch(): String = JSONObject().put("type", "StartMatch").toString()

    fun kickPlayer(targetId: Int): String = JSONObject()
        .put("type", "KickPlayer")
        .put("target_id", targetId)
        .toString()

    fun returnToLobby(): String = JSONObject().put("type", "ReturnToLobby").toString()

    fun chat(text: String): String = JSONObject()
        .put("type", "Chat")
        .put("text", text.trim().take(200))
        .toString()
}
