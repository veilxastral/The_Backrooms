package com.liminal.backrooms

import androidx.compose.ui.graphics.Color
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.sqrt

enum class AccountType { GUEST, GOOGLE }

enum class ItemRarity(val color: Color, val labelTr: String, val labelEn: String) {
    COMMON(Color(0xFFA8A390), "STANDART", "COMMON"),
    RARE(Color(0xFF6EE7F0), "NADİR", "RARE"),
    EPIC(Color(0xFFE87A30), "EPİK", "EPIC"),
    LEGENDARY(Color(0xFFE8C547), "EFSANEVİ", "LEGENDARY")
}

data class SuitCosmetic(
    val id: String,
    val nativeSkinId: Int,
    val nameTr: String,
    val nameEn: String,
    val descTr: String,
    val descEn: String,
    val primary: Color,
    val trim: Color,
    val visor: Color,
    val rarity: ItemRarity,
    val priceBp: Int,
    val unlockLevel: Int = 1,
    val passExclusive: Boolean = false
)

data class FootprintCosmetic(
    val id: String,
    val nativeStyleId: Int,
    val nameTr: String,
    val nameEn: String,
    val descTr: String,
    val descEn: String,
    val color: Color,
    val glowing: Boolean,
    val rarity: ItemRarity,
    val priceBp: Int,
    val passExclusive: Boolean = false
)

data class BannerCosmetic(
    val id: String,
    val nameTr: String,
    val nameEn: String,
    val tag: String,
    val accent: Color,
    val bgStart: Color,
    val bgEnd: Color,
    val rarity: ItemRarity,
    val priceBp: Int,
    val passExclusive: Boolean = false
)

enum class RewardKind { CREDITS, SUIT, FOOTPRINT, BANNER }

data class PassReward(
    val kind: RewardKind,
    val amountBp: Int = 0,
    val itemId: String = "",
    val labelTr: String,
    val labelEn: String
)

data class BattlePassTier(
    val tier: Int,
    val requiredSeasonXp: Int,
    val freeReward: PassReward,
    val premiumReward: PassReward
)

data class LevelProgress(
    val level: Int,
    val xpIntoLevel: Int,
    val xpForNextLevel: Int,
    val fraction: Float
)

data class RunRewardBreakdown(
    val xpEarned: Int,
    val bpEarned: Int,
    val seasonXpEarned: Int,
    val escaped: Boolean,
    val previousLevel: Int,
    val newLevel: Int
) {
    val leveledUp: Boolean get() = newLevel > previousLevel
}

data class PlayerProfileState(
    val accountType: AccountType = AccountType.GUEST,
    val googleSub: String = "",
    val googleEmail: String = "",
    val googleDisplayName: String = "",
    val googlePhotoUrl: String = "",
    val totalXp: Int = 0,
    val seasonXp: Int = 0,
    val almondCredits: Int = 250, // Welcome allowance to try the shop immediately
    val runsCompleted: Int = 0,
    val escapes: Int = 0,
    val totalDistanceM: Float = 0f,
    val totalFuses: Int = 0,
    val totalNotes: Int = 0,
    val totalRevives: Int = 0,
    val unlockedSuitIds: Set<String> = setOf("classic_yellow", "meg_orange"),
    val unlockedFootprintIds: Set<String> = setOf("dust_boot"),
    val unlockedBannerIds: Set<String> = setOf("async_tape"),
    val equippedSuitId: String = "classic_yellow",
    val equippedFootprintId: String = "dust_boot",
    val equippedBannerId: String = "async_tape",
    val battlePassPremiumUnlocked: Boolean = false,
    val claimedFreeTiers: Set<Int> = emptySet(),
    val claimedPremiumTiers: Set<Int> = emptySet(),
    val lastProcessedRunSignature: String = ""
) {
    val equippedSuit: SuitCosmetic get() = SuitCatalog.byId(equippedSuitId)
    val equippedFootprint: FootprintCosmetic get() = FootprintCatalog.byId(equippedFootprintId)
    val equippedBanner: BannerCosmetic get() = BannerCatalog.byId(equippedBannerId)
    val levelProgress: LevelProgress get() = ProgressionCalculator.levelForXp(totalXp)
    val currentPassTier: Int get() = BattlePassCatalog.currentTier(seasonXp)
}

object SuitCatalog {
    val items: List<SuitCosmetic> = listOf(
        SuitCosmetic(
            id = "classic_yellow",
            nativeSkinId = 0,
            nameTr = "ASYNC KLASİK",
            nameEn = "ASYNC CLASSIC",
            descTr = "Standart sarı biyo-koruma tulumu",
            descEn = "Standard yellow bio-containment suit",
            primary = Color(0xFFEBC729),
            trim = Color(0xFF1A1C1F),
            visor = Color(0xFFF5B85C),
            rarity = ItemRarity.COMMON,
            priceBp = 0
        ),
        SuitCosmetic(
            id = "meg_orange",
            nativeSkinId = 1,
            nameTr = "M.E.G. KURTARMA",
            nameEn = "M.E.G. RESCUE",
            descTr = "Yüksek görünürlüklü saha arama tulumu",
            descEn = "High-visibility field rescue suit",
            primary = Color(0xFFF26B1F),
            trim = Color(0xFF24262B),
            visor = Color(0xFFFFC766),
            rarity = ItemRarity.COMMON,
            priceBp = 0
        ),
        SuitCosmetic(
            id = "bio_white",
            nativeSkinId = 2,
            nameTr = "BİYO-KORUMA BEYAZ",
            nameEn = "BIO-SHIELD WHITE",
            descTr = "Steril karantina ve arşiv ekibi zırhı",
            descEn = "Sterile quarantine and archive crew suit",
            primary = Color(0xFFE6EBE0),
            trim = Color(0xFF2E3842),
            visor = Color(0xFF59EBFF),
            rarity = ItemRarity.RARE,
            priceBp = 160
        ),
        SuitCosmetic(
            id = "slate_recon",
            nativeSkinId = 3,
            nameTr = "ÇELİK KEŞİF",
            nameEn = "SLATE RECON",
            descTr = "Seviye 1 beton tonlarında taktik tulum",
            descEn = "Level 1 concrete-toned tactical rig",
            primary = Color(0xFF57697D),
            trim = Color(0xFF171C21),
            visor = Color(0xFFFAC74D),
            rarity = ItemRarity.RARE,
            priceBp = 220,
            unlockLevel = 2
        ),
        SuitCosmetic(
            id = "field_olive",
            nativeSkinId = 4,
            nameTr = "SAHA ZEYTİNİ",
            nameEn = "FIELD OLIVE",
            descTr = "Dış katlar için mat keşif kıyafeti",
            descEn = "Matte expedition suit for outdoor levels",
            primary = Color(0xFF5C7547),
            trim = Color(0xFF1F1C17),
            visor = Color(0xFFBDF56B),
            rarity = ItemRarity.RARE,
            priceBp = 280
        ),
        SuitCosmetic(
            id = "poolrooms_teal",
            nativeSkinId = 5,
            nameTr = "HAVUZLAR SERİSİ",
            nameEn = "POOLROOMS SERIES",
            descTr = "Parlak turkuaz seramik kaplı dalgıç tulum",
            descEn = "Glossy turquoise ceramic-coated suit",
            primary = Color(0xFF24B8C2),
            trim = Color(0xFFD6EBF0),
            visor = Color(0xFF80FFF0),
            rarity = ItemRarity.EPIC,
            priceBp = 380
        ),
        SuitCosmetic(
            id = "crimson_runner",
            nativeSkinId = 6,
            nameTr = "SEVİYE ! KOŞUCUSU",
            nameEn = "LEVEL ! RUNNER",
            descTr = "Acil çıkış koridorlarına özel kızıl zırh",
            descEn = "Crimson armor forged for emergency halls",
            primary = Color(0xFFC71F24),
            trim = Color(0xFF141214),
            visor = Color(0xFFFF4D38),
            rarity = ItemRarity.EPIC,
            priceBp = 520
        ),
        SuitCosmetic(
            id = "liminal_gold",
            nativeSkinId = 7,
            nameTr = "ALTIN ARŞİV",
            nameEn = "ARCHIVE GOLD",
            descTr = "Fırçalanmış altın metalik efsanevi tulum",
            descEn = "Brushed metallic gold legendary suit",
            primary = Color(0xFFEBC03D),
            trim = Color(0xFF1F1A0F),
            visor = Color(0xFFFFF09E),
            rarity = ItemRarity.LEGENDARY,
            priceBp = 780,
            passExclusive = true
        )
    )

    fun byId(id: String): SuitCosmetic = items.firstOrNull { it.id == id } ?: items.first()
}

object FootprintCatalog {
    val items: List<FootprintCosmetic> = listOf(
        FootprintCosmetic(
            id = "dust_boot",
            nativeStyleId = 0,
            nameTr = "TOZLU BOT İZİ",
            nameEn = "DUST BOOTPRINT",
            descTr = "Standart sönümlenen bot izi",
            descEn = "Standard fading rubber bootprint",
            color = Color(0xFF7D7462),
            glowing = false,
            rarity = ItemRarity.COMMON,
            priceBp = 0
        ),
        FootprintCosmetic(
            id = "damp_carpet",
            nativeStyleId = 1,
            nameTr = "ISLAK HALI İZİ",
            nameEn = "DAMP CARPET",
            descTr = "Seviye 0 neminden koyu yansımalı iz",
            descEn = "Dark wet sheen print from damp carpet",
            color = Color(0xFF4F7A8A),
            glowing = false,
            rarity = ItemRarity.COMMON,
            priceBp = 120
        ),
        FootprintCosmetic(
            id = "amber_flare",
            nativeStyleId = 2,
            nameTr = "KEHRİBAR PARILTI",
            nameEn = "AMBER PHOSPHOR",
            descTr = "ASYNC sarı fosforlu 14 sn parlayan iz",
            descEn = "ASYNC amber phosphor glowing trail (14s)",
            color = Color(0xFFFAB838),
            glowing = true,
            rarity = ItemRarity.RARE,
            priceBp = 240
        ),
        FootprintCosmetic(
            id = "cyan_almond",
            nativeStyleId = 3,
            nameTr = "BADEM IŞILTISI",
            nameEn = "ALMOND GLOW",
            descTr = "Turkuaz Badem Suyu izi bırakır",
            descEn = "Leaves luminous turquoise Almond trails",
            color = Color(0xFF3DF0FA),
            glowing = true,
            rarity = ItemRarity.RARE,
            priceBp = 340
        ),
        FootprintCosmetic(
            id = "crimson_echo",
            nativeStyleId = 4,
            nameTr = "KIRMIZI YANKI",
            nameEn = "CRIMSON ECHO",
            descTr = "Seviye ! acil alarm kırmızısı iz",
            descEn = "Level ! emergency crimson boot trail",
            color = Color(0xFFFA332E),
            glowing = true,
            rarity = ItemRarity.EPIC,
            priceBp = 460
        ),
        FootprintCosmetic(
            id = "void_static",
            nativeStyleId = 5,
            nameTr = "HİÇLİK STATİK",
            nameEn = "VOID STATIC",
            descTr = "Mor-beyaz VHS bozulmalı efsanevi iz",
            descEn = "Ultraviolet VHS static legendary trail",
            color = Color(0xFFCC8FFF),
            glowing = true,
            rarity = ItemRarity.LEGENDARY,
            priceBp = 680,
            passExclusive = true
        )
    )

    fun byId(id: String): FootprintCosmetic = items.firstOrNull { it.id == id } ?: items.first()
}

object BannerCatalog {
    val items: List<BannerCosmetic> = listOf(
        BannerCosmetic("async_tape", "ARŞİV KASEDİ 04", "ARCHIVE TAPE 04", "VHS-04", Color(0xFFE8C547), Color(0xFF282410), Color(0xFF10120B), ItemRarity.COMMON, 0),
        BannerCosmetic("meg_field", "M.E.G. SAHA EKİBİ", "M.E.G. FIELD CREW", "MEG-01", Color(0xFF6EE7F0), Color(0xFF0E2A30), Color(0xFF0C1214), ItemRarity.RARE, 150),
        BannerCosmetic("pool_calm", "HAVUZ DİNGİNLİĞİ", "POOL SANCTUARY", "LVL-37", Color(0xFF5CE1D6), Color(0xFF10343A), Color(0xFF0B171A), ItemRarity.RARE, 210),
        BannerCosmetic("red_siren", "ACİL ÇIKIŞ", "EMERGENCY RUN", "LVL-!", Color(0xFFE0483A), Color(0xFF3B0E0C), Color(0xFF140B0B), ItemRarity.EPIC, 320),
        BannerCosmetic("party_guest", "EĞLENCE DAVETLİSİ", "PARTY GUEST =)", "FUN", Color(0xFFFFC933), Color(0xFF422126), Color(0xFF171012), ItemRarity.EPIC, 390),
        BannerCosmetic("golden_file", "SINIR DIŞI DOSYA", "CLASSIFIED GOLD", "S-01", Color(0xFFE8C547), Color(0xFF3D2E0A), Color(0xFF141108), ItemRarity.LEGENDARY, 550, passExclusive = true)
    )

    fun byId(id: String): BannerCosmetic = items.firstOrNull { it.id == id } ?: items.first()
}

object BattlePassCatalog {
    const val SEASON_XP_PER_TIER = 400
    const val PREMIUM_PREVIEW_COST_BP = 650

    val tiers: List<BattlePassTier> = (1..20).map { t ->
        val reqXp = t * SEASON_XP_PER_TIER
        val freeReward = when (t) {
            2 -> PassReward(RewardKind.CREDITS, amountBp = 90, labelTr = "90 BP", labelEn = "90 BP")
            4 -> PassReward(RewardKind.BANNER, itemId = "meg_field", labelTr = "M.E.G. Afişi", labelEn = "M.E.G. Banner")
            6 -> PassReward(RewardKind.CREDITS, amountBp = 120, labelTr = "120 BP", labelEn = "120 BP")
            8 -> PassReward(RewardKind.FOOTPRINT, itemId = "damp_carpet", labelTr = "Islak Halı İzi", labelEn = "Damp Carpet")
            10 -> PassReward(RewardKind.SUIT, itemId = "bio_white", labelTr = "Biyo-Beyaz Kostüm", labelEn = "Bio-Shield Suit")
            12 -> PassReward(RewardKind.CREDITS, amountBp = 160, labelTr = "160 BP", labelEn = "160 BP")
            15 -> PassReward(RewardKind.FOOTPRINT, itemId = "amber_flare", labelTr = "Kehribar İz", labelEn = "Amber Trail")
            18 -> PassReward(RewardKind.CREDITS, amountBp = 220, labelTr = "220 BP", labelEn = "220 BP")
            20 -> PassReward(RewardKind.BANNER, itemId = "pool_calm", labelTr = "Havuz Afişi", labelEn = "Pool Banner")
            else -> PassReward(RewardKind.CREDITS, amountBp = 45 + t * 4, labelTr = "${45 + t * 4} BP", labelEn = "${45 + t * 4} BP")
        }
        val premiumReward = when (t) {
            1 -> PassReward(RewardKind.BANNER, itemId = "red_siren", labelTr = "Acil Çıkış Afişi", labelEn = "Emergency Banner")
            3 -> PassReward(RewardKind.SUIT, itemId = "slate_recon", labelTr = "Çelik Keşif", labelEn = "Slate Recon")
            5 -> PassReward(RewardKind.FOOTPRINT, itemId = "cyan_almond", labelTr = "Badem Işıltısı", labelEn = "Almond Glow")
            8 -> PassReward(RewardKind.SUIT, itemId = "field_olive", labelTr = "Saha Zeytini", labelEn = "Field Olive")
            10 -> PassReward(RewardKind.BANNER, itemId = "party_guest", labelTr = "Eğlence Afişi", labelEn = "Party Banner")
            12 -> PassReward(RewardKind.SUIT, itemId = "poolrooms_teal", labelTr = "Havuzlar Serisi", labelEn = "Poolrooms Suit")
            14 -> PassReward(RewardKind.FOOTPRINT, itemId = "crimson_echo", labelTr = "Kırmızı Yankı", labelEn = "Crimson Echo")
            16 -> PassReward(RewardKind.SUIT, itemId = "crimson_runner", labelTr = "Seviye ! Koşucusu", labelEn = "Level ! Runner")
            18 -> PassReward(RewardKind.FOOTPRINT, itemId = "void_static", labelTr = "Hiçlik Statik", labelEn = "Void Static")
            19 -> PassReward(RewardKind.BANNER, itemId = "golden_file", labelTr = "Sınır Dışı Afiş", labelEn = "Classified Gold")
            20 -> PassReward(RewardKind.SUIT, itemId = "liminal_gold", labelTr = "Altın Arşiv", labelEn = "Archive Gold")
            else -> PassReward(RewardKind.CREDITS, amountBp = 80 + t * 8, labelTr = "${80 + t * 8} BP", labelEn = "${80 + t * 8} BP")
        }
        BattlePassTier(t, reqXp, freeReward, premiumReward)
    }

    fun currentTier(seasonXp: Int): Int =
        (seasonXp.coerceAtLeast(0) / SEASON_XP_PER_TIER).coerceIn(0, tiers.size)
}

object ProgressionCalculator {
    fun levelForXp(totalXp: Int): LevelProgress {
        val safeXp = totalXp.coerceAtLeast(0)
        // Smooth studio curve: Lv 1->2 = 250 XP, Lv 2->3 = 350 XP, growing gently
        var level = 1
        var rem = safeXp
        while (level < 100) {
            val need = 250 + (level - 1) * 100
            if (rem < need) {
                return LevelProgress(
                    level = level,
                    xpIntoLevel = rem,
                    xpForNextLevel = need,
                    fraction = (rem.toFloat() / need.toFloat()).coerceIn(0f, 1f)
                )
            }
            rem -= need
            level++
        }
        return LevelProgress(100, 0, 1, 1f)
    }

    fun signatureFor(stats: RunStatsModel): String =
        "${stats.elapsedSec.toInt()}_${stats.maxDistanceM.toInt()}_${stats.escapes}_${stats.fusesActivated}_${stats.notesFound}_${stats.revives}_${stats.reason}"

    fun computeRunReward(stats: RunStatsModel, currentTotalXp: Int): RunRewardBreakdown {
        val escaped = stats.reason.contains("escape", ignoreCase = true) || stats.escapes > 0
        val timeBonus = (stats.elapsedSec * 0.65f).toInt().coerceIn(10, 180)
        val distBonus = (stats.maxDistanceM * 0.9f).toInt().coerceIn(0, 260)
        val fuseBonus = stats.fusesActivated * 95
        val noteBonus = stats.notesFound * 65
        val reviveBonus = stats.revives * 80
        val escapeBonus = if (escaped) 240 else 45

        val xp = max(40, timeBonus + distBonus + fuseBonus + noteBonus + reviveBonus + escapeBonus)
        val bp = max(25, floor(xp * 0.34f).toInt() + if (escaped) 70 else 0)
        val seasonXp = max(55, (xp * 1.15f).toInt())

        val prevLv = levelForXp(currentTotalXp).level
        val nextLv = levelForXp(currentTotalXp + xp).level
        return RunRewardBreakdown(
            xpEarned = xp,
            bpEarned = bp,
            seasonXpEarned = seasonXp,
            escaped = escaped,
            previousLevel = prevLv,
            newLevel = nextLv
        )
    }

    fun rankTitle(level: Int, lang: AppLang): String = when {
        level >= 40 -> if (lang == AppLang.EN) "ARCHIVE SOVEREIGN" else "ARŞİV HAKİMİ"
        level >= 25 -> if (lang == AppLang.EN) "M.E.G. COMMANDER" else "M.E.G. KOMUTANI"
        level >= 15 -> if (lang == AppLang.EN) "NOCLIP VETERAN" else "NOCLIP GAZİSİ"
        level >= 8 -> if (lang == AppLang.EN) "SECTOR SPECIALIST" else "SEKTÖR UZMANI"
        level >= 4 -> if (lang == AppLang.EN) "FIELD SCOUT" else "SAHA İZCİSİ"
        else -> if (lang == AppLang.EN) "ASYNC RECRUIT" else "ASYNC STAJYERİ"
    }

    fun rankPowerBadge(level: Int): Int = sqrt(level.toDouble()).toInt().coerceAtLeast(1)
}
