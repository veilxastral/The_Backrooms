package com.liminal.backrooms

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

class ProfileStore(context: Context) {
    private val prefs = context.getSharedPreferences("backrooms_liminal_profile_v1", Context.MODE_PRIVATE)

    fun load(): PlayerProfileState {
        val raw = prefs.getString("state_json", null) ?: return PlayerProfileState()
        return try {
            val obj = JSONObject(raw)
            val accRaw = obj.optString("account_type", "GUEST")
            val acc = if (accRaw == "GOOGLE") AccountType.GOOGLE else AccountType.GUEST
            PlayerProfileState(
                accountType = acc,
                googleSub = obj.optString("google_sub", ""),
                googleEmail = obj.optString("google_email", ""),
                googleDisplayName = obj.optString("google_display_name", ""),
                googlePhotoUrl = obj.optString("google_photo_url", ""),
                totalXp = obj.optInt("total_xp", 0).coerceAtLeast(0),
                seasonXp = obj.optInt("season_xp", 0).coerceAtLeast(0),
                almondCredits = obj.optInt("almond_credits", 250).coerceAtLeast(0),
                runsCompleted = obj.optInt("runs_completed", 0).coerceAtLeast(0),
                escapes = obj.optInt("escapes", 0).coerceAtLeast(0),
                totalDistanceM = obj.optDouble("total_distance_m", 0.0).toFloat().coerceAtLeast(0f),
                totalFuses = obj.optInt("total_fuses", 0).coerceAtLeast(0),
                totalNotes = obj.optInt("total_notes", 0).coerceAtLeast(0),
                totalRevives = obj.optInt("total_revives", 0).coerceAtLeast(0),
                unlockedSuitIds = readStringSet(obj.optJSONArray("unlocked_suits"))
                    .ifEmpty { setOf("classic_yellow", "meg_orange") } + setOf("classic_yellow", "meg_orange"),
                unlockedFootprintIds = readStringSet(obj.optJSONArray("unlocked_footprints"))
                    .ifEmpty { setOf("dust_boot") } + setOf("dust_boot"),
                unlockedBannerIds = readStringSet(obj.optJSONArray("unlocked_banners"))
                    .ifEmpty { setOf("async_tape") } + setOf("async_tape"),
                equippedSuitId = obj.optString("equipped_suit", "classic_yellow"),
                equippedFootprintId = obj.optString("equipped_footprint", "dust_boot"),
                equippedBannerId = obj.optString("equipped_banner", "async_tape"),
                battlePassPremiumUnlocked = obj.optBoolean("bp_premium", false),
                claimedFreeTiers = readIntSet(obj.optJSONArray("claimed_free")),
                claimedPremiumTiers = readIntSet(obj.optJSONArray("claimed_premium")),
                lastProcessedRunSignature = obj.optString("last_run_sig", "")
            )
        } catch (_: Throwable) {
            PlayerProfileState()
        }
    }

    fun save(state: PlayerProfileState) {
        val obj = JSONObject().apply {
            put("account_type", state.accountType.name)
            put("google_sub", state.googleSub)
            put("google_email", state.googleEmail)
            put("google_display_name", state.googleDisplayName)
            put("google_photo_url", state.googlePhotoUrl)
            put("total_xp", state.totalXp)
            put("season_xp", state.seasonXp)
            put("almond_credits", state.almondCredits)
            put("runs_completed", state.runsCompleted)
            put("escapes", state.escapes)
            put("total_distance_m", state.totalDistanceM.toDouble())
            put("total_fuses", state.totalFuses)
            put("total_notes", state.totalNotes)
            put("total_revives", state.totalRevives)
            put("unlocked_suits", JSONArray(state.unlockedSuitIds.toList()))
            put("unlocked_footprints", JSONArray(state.unlockedFootprintIds.toList()))
            put("unlocked_banners", JSONArray(state.unlockedBannerIds.toList()))
            put("equipped_suit", state.equippedSuitId)
            put("equipped_footprint", state.equippedFootprintId)
            put("equipped_banner", state.equippedBannerId)
            put("bp_premium", state.battlePassPremiumUnlocked)
            put("claimed_free", JSONArray(state.claimedFreeTiers.toList()))
            put("claimed_premium", JSONArray(state.claimedPremiumTiers.toList()))
            put("last_run_sig", state.lastProcessedRunSignature)
        }
        prefs.edit().putString("state_json", obj.toString()).apply()
    }

    fun resetAll(): PlayerProfileState {
        prefs.edit().clear().apply()
        return PlayerProfileState()
    }

    private fun readStringSet(arr: JSONArray?): Set<String> {
        if (arr == null) return emptySet()
        return buildSet {
            for (i in 0 until arr.length()) {
                val s = arr.optString(i, "")
                if (s.isNotEmpty()) add(s)
            }
        }
    }

    private fun readIntSet(arr: JSONArray?): Set<Int> {
        if (arr == null) return emptySet()
        return buildSet {
            for (i in 0 until arr.length()) {
                add(arr.optInt(i, -1))
            }
        }.filter { it in 1..100 }.toSet()
    }
}
