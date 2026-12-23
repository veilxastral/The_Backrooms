package com.liminal.backrooms

import android.content.Context

class SettingsStore(context: Context) {
    private val prefs = context.getSharedPreferences("backrooms_liminal_prefs", Context.MODE_PRIVATE)

    fun load(): GameSettings {
        val langRaw = prefs.getString("lang", "TR") ?: "TR"
        val lang = if (langRaw == "EN") AppLang.EN else AppLang.TR
        return GameSettings(
            qualityLevel = prefs.getInt("qualityLevel", 2).coerceIn(0, 3),
            vhsFxEnabled = prefs.getBoolean("vhsFxEnabled", true),
            fovDeg = prefs.getFloat("fovDeg", 75f).coerceIn(60f, 95f),
            masterVol = prefs.getFloat("masterVol", 0.85f).coerceIn(0f, 1f),
            ambienceVol = prefs.getFloat("ambienceVol", 0.80f).coerceIn(0f, 1f),
            sfxVol = prefs.getFloat("sfxVol", 0.90f).coerceIn(0f, 1f),
            invertY = prefs.getBoolean("invertY", false),
            touchSens = prefs.getFloat("touchSens", 1.0f).coerceIn(0.35f, 2.5f),
            showFps = prefs.getBoolean("showFps", true),
            lang = lang,
            playerName = prefs.getString("playerName", "ASYNC-07") ?: "ASYNC-07",
            colorIdx = prefs.getInt("colorIdx", 0).coerceIn(0, 5),
            serverUrl = prefs.getString("serverUrl", "wss://backrooms.eaquel.blahaj.tr/ws") ?: "wss://backrooms.eaquel.blahaj.tr/ws"
        )
    }

    fun save(settings: GameSettings) {
        prefs.edit()
            .putInt("qualityLevel", settings.qualityLevel)
            .putBoolean("vhsFxEnabled", settings.vhsFxEnabled)
            .putFloat("fovDeg", settings.fovDeg)
            .putFloat("masterVol", settings.masterVol)
            .putFloat("ambienceVol", settings.ambienceVol)
            .putFloat("sfxVol", settings.sfxVol)
            .putBoolean("invertY", settings.invertY)
            .putFloat("touchSens", settings.touchSens)
            .putBoolean("showFps", settings.showFps)
            .putString("lang", settings.lang.name)
            .putString("playerName", settings.playerName.take(20))
            .putInt("colorIdx", settings.colorIdx)
            .putString("serverUrl", settings.serverUrl.trim())
            .apply()
    }
}
