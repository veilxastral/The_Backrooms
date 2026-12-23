package com.liminal.backrooms

import androidx.compose.ui.graphics.Color

data class LevelInfo(
    val id: Int,
    val wireName: String,
    val code: String,
    val nameTr: String,
    val nameEn: String,
    val hazardTr: String,
    val hazardEn: String,
    val ruleTr: String,
    val ruleEn: String,
    val accentHex: Long,
    val isSafe: Boolean,
    val isExtreme: Boolean,
    val entities: List<Int> = emptyList(),
    val hasOpenSky: Boolean = false
) {
    val accentColor: Color get() = Color(accentHex)
    fun name(lang: AppLang): String = if (lang == AppLang.EN) nameEn else nameTr
    fun hazard(lang: AppLang): String = if (lang == AppLang.EN) hazardEn else hazardTr
    fun rule(lang: AppLang): String = if (lang == AppLang.EN) ruleEn else ruleTr
}

data class EntityInfo(
    val id: Int,
    val wireName: String,
    val nameTr: String,
    val nameEn: String,
    val threatTr: String,
    val threatEn: String,
    val descTr: String,
    val descEn: String,
    val counterplayTr: String,
    val counterplayEn: String,
    val accentHex: Long,
    val isFriendly: Boolean = false,
    val habitatCodes: String
) {
    val accentColor: Color get() = Color(accentHex)
    fun name(lang: AppLang): String = if (lang == AppLang.EN) nameEn else nameTr
    fun threat(lang: AppLang): String = if (lang == AppLang.EN) threatEn else threatTr
    fun desc(lang: AppLang): String = if (lang == AppLang.EN) descEn else descTr
    fun counterplay(lang: AppLang): String = if (lang == AppLang.EN) counterplayEn else counterplayTr
}

/**
 * Exact 1-to-1 mirror of crates/backrooms-core/src/levels.rs (indices 0..=24),
 * BiomeId serde names in crates/backrooms-core/src/world.rs, and EntityKind (0..=5)
 * in crates/backrooms-core/src/proto.rs.
 */
object LevelCatalog {
    // EntityKind indices matching proto.rs
    const val ENT_BACTERIA = 0
    const val ENT_SMILER = 1
    const val ENT_HOUND = 2
    const val ENT_PARTYGOER = 3
    const val ENT_SKIN_STEALER = 4
    const val ENT_PLUSH_DINO = 5

    val ALL: List<LevelInfo> = listOf(
        // 0: Level 0 — Threshold / The Lobby
        LevelInfo(
            id = 0,
            wireName = "Level0Lobby",
            code = "LEVEL 0",
            nameTr = "Eşik · Çürük Lobi",
            nameEn = "Threshold · The Lobby",
            hazardTr = "Sınıf 1 · Güvenli",
            hazardEn = "Class 1 · Safe",
            ruleTr = "Cızırdayan ışıkları takip edin, kavşakları çubuk ışıkla işaretleyin, karanlıktan kaçının.",
            ruleEn = "Follow buzzing lights, mark intersections with glowsticks, avoid blackout zones.",
            accentHex = 0xFFD8C87A,
            isSafe = true,
            isExtreme = false,
            entities = listOf(ENT_BACTERIA)
        ),
        // 1: Level 1 — Habitable Zone
        LevelInfo(
            id = 1,
            wireName = "Level1Habitable",
            code = "LEVEL 1",
            nameTr = "Yaşanabilir Bölge",
            nameEn = "Habitable Zone",
            hazardTr = "Sınıf 1 · Kaynaklı",
            hazardEn = "Class 1 · Supplies",
            ruleTr = "Işıklar yanarken kasalardan malzeme toplayın; karartmada fenerle bir arada kalın.",
            ruleEn = "Loot crates during lighted phases; stick together with flashlights during blackouts.",
            accentHex = 0xFFC9A426,
            isSafe = true,
            isExtreme = false,
            entities = listOf(ENT_HOUND, ENT_SMILER, ENT_SKIN_STEALER)
        ),
        // 2: Level 2 — Pipe Dreams
        LevelInfo(
            id = 2,
            wireName = "Level2PipeDreams",
            code = "LEVEL 2",
            nameTr = "Boru Düşleri",
            nameEn = "Pipe Dreams",
            hazardTr = "Sınıf 3 · Tehlikeli",
            hazardEn = "Class 3 · Unsafe",
            ruleTr = "Kör köşelere dikkat edin, buhar borularından kaçının; Smiler'a fener tutun.",
            ruleEn = "Watch blind corners, avoid hot steam pipes, and shine your beam directly on Smilers.",
            accentHex = 0xFFFF7B3B,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_SMILER, ENT_BACTERIA)
        ),
        // 3: Level 37 — Sublimity / Poolrooms
        LevelInfo(
            id = 3,
            wireName = "Poolrooms",
            code = "LEVEL 37",
            nameTr = "Yücelik · Havuz Odaları",
            nameEn = "Sublimity · Poolrooms",
            hazardTr = "Sınıf 0 · Huzurlu",
            hazardEn = "Class 0 · Safe",
            ruleTr = "Güneşli turkuaz sularda akıl sağlığınızı yenileyin; koyu çukurlardan uzak durun.",
            ruleEn = "Restore sanity beneath sunlit turquoise tiles; avoid deep unlit basins.",
            accentHex = 0xFF3CB8C4,
            isSafe = true,
            isExtreme = false,
            entities = emptyList()
        ),
        // 4: Level 3 — Electrical Station
        LevelInfo(
            id = 4,
            wireName = "Level3Electrical",
            code = "LEVEL 3",
            nameTr = "Elektrik İstasyonu",
            nameEn = "Electrical Station",
            hazardTr = "Sınıf 4 · Yüksek Risk",
            hazardEn = "Class 4 · High Risk",
            ruleTr = "Kıvılcım atan paneller ve siyah çamurdan kaçının; bolca pil ve sigorta bulunur.",
            ruleEn = "Avoid sparking breaker panels and black sludge; abundant batteries and fuses spawn here.",
            accentHex = 0xFF7CCBFF,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_HOUND, ENT_SKIN_STEALER, ENT_SMILER)
        ),
        // 5: Level 4 — Abandoned Office
        LevelInfo(
            id = 5,
            wireName = "Level4Office",
            code = "LEVEL 4",
            nameTr = "Terk Edilmiş Ofis",
            nameEn = "Abandoned Office",
            hazardTr = "Sınıf 1 · Güvenli",
            hazardEn = "Class 1 · Safe",
            ruleTr = "Badem Suyu depolayın, karartılmamış pencerelerden kesinlikle uzak durun.",
            ruleEn = "Stock up on Almond Water and stay away from un-blacked-out windows.",
            accentHex = 0xFFB5C7D9,
            isSafe = true,
            isExtreme = false,
            entities = listOf(ENT_HOUND)
        ),
        // 6: Level 5 — Terror Hotel
        LevelInfo(
            id = 6,
            wireName = "Level5Hotel",
            code = "LEVEL 5",
            nameTr = "Dehşet Oteli",
            nameEn = "Terror Hotel",
            hazardTr = "Sınıf 2 · Ürkütücü",
            hazardEn = "Class 2 · Unsafe",
            ruleTr = "Asansörde 13 ve üzeri katlara basmayın; karanlık balo odalarında dikkatli olun.",
            ruleEn = "Never press floor 13+ on the elevators; tread carefully in dim ballroom wings.",
            accentHex = 0xFFC99D44,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_SKIN_STEALER, ENT_HOUND, ENT_SMILER)
        ),
        // 7: Level 6 — Lights Out
        LevelInfo(
            id = 7,
            wireName = "Level6LightsOut",
            code = "LEVEL 6",
            nameTr = "Işıklar Kapalı",
            nameEn = "Lights Out",
            hazardTr = "Sınıf 5 · Zifiri Karanlık",
            hazardEn = "Pending · Total Dark",
            ruleTr = "Işıklar burada neredeyse hiç çalışmaz. Duvarlara tutunun, sesleri dinleyin.",
            ruleEn = "External lights barely function here. Hug the walls and trust directional audio cues.",
            accentHex = 0xFF5D728A,
            isSafe = false,
            isExtreme = true,
            entities = listOf(ENT_SMILER, ENT_BACTERIA)
        ),
        // 8: Level 7 — Thalassophobia
        LevelInfo(
            id = 8,
            wireName = "Level7Thalassophobia",
            code = "LEVEL 7",
            nameTr = "Talasofobi · Sonsuz Okyanus",
            nameEn = "Thalassophobia",
            hazardTr = "Sınıf 4 · Derin Su",
            hazardEn = "Class 4 · Deep Ocean",
            ruleTr = "Sığ ahşap iskelelerden ilerleyin, derin karanlıkta fenerinizi açık tutun.",
            ruleEn = "Cross floating wooden docks carefully; keep your light ready over the dark ocean.",
            accentHex = 0xFF3A8BB8,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_SKIN_STEALER, ENT_BACTERIA)
        ),
        // 9: Level 8 — Cave Systems
        LevelInfo(
            id = 9,
            wireName = "Level8Caves",
            code = "LEVEL 8",
            nameTr = "Mağara Sistemleri",
            nameEn = "Cave Systems",
            hazardTr = "Sınıf 4/5 · Mağara",
            hazardEn = "Class 4/5 · Cavern",
            ruleTr = "Piller hızla tükenir! Mavi-yeşil ışık kürelerini takip edin, kızıl yosunlardan kaçının.",
            ruleEn = "Batteries drain fast due to entropy! Follow cyan light wisps and avoid crimson moss.",
            accentHex = 0xFF39E0C8,
            isSafe = false,
            isExtreme = true,
            entities = listOf(ENT_HOUND, ENT_BACTERIA)
        ),
        // 10: Level 9 — Darkened Suburbs
        LevelInfo(
            id = 10,
            wireName = "Level9Suburbs",
            code = "LEVEL 9",
            nameTr = "Karanlık Banliyö",
            nameEn = "Darkened Suburbs",
            hazardTr = "Sınıf 5 · İstilalı",
            hazardEn = "Class 5 · Infested",
            ruleTr = "Yoğun sise ve rastgele evlere girmeyin; oklu sokak lambalarını takip edin.",
            ruleEn = "Avoid thick mist and random houses; stick to flickering sodium streetlamps.",
            accentHex = 0xFFF0A94A,
            isSafe = false,
            isExtreme = true,
            entities = listOf(ENT_SKIN_STEALER, ENT_SMILER, ENT_HOUND),
            hasOpenSky = true
        ),
        // 11: Level 10 — Bumper Crop / Wheatfield
        LevelInfo(
            id = 11,
            wireName = "Level10Wheatfield",
            code = "LEVEL 10",
            nameTr = "Bereketli Hasat · Buğday Tarlası",
            nameEn = "Bumper Crop · Wheatfield",
            hazardTr = "Sınıf 1 · Huzurlu",
            hazardEn = "Class 1 · Calm",
            ruleTr = "Ahşap ahırlarda soluklanın, toprağı kazmayın; toprak yolu takip edin.",
            ruleEn = "Rest inside wooden barns, never dig the soil, follow the dirt tracks.",
            accentHex = 0xFFD4B558,
            isSafe = true,
            isExtreme = false,
            entities = emptyList(),
            hasOpenSky = true
        ),
        // 12: Level 11 — The Endless City
        LevelInfo(
            id = 12,
            wireName = "Level11City",
            code = "LEVEL 11",
            nameTr = "Sonsuz Şehir",
            nameEn = "The Endless City",
            hazardTr = "Sınıf 2 · Metropol",
            hazardEn = "Class 2 · Nexus Hub",
            ruleTr = "Dükkan önlerinden erzak toplayın; mor parlayan kapılar Seviye 3999'a açılır.",
            ruleEn = "Scavenge open storefronts across the quiet metropolis; watch for neon exits.",
            accentHex = 0xFFFF9E44,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_HOUND),
            hasOpenSky = true
        ),
        // 13: Level 14 — Paradise / Crimson Forest
        LevelInfo(
            id = 13,
            wireName = "Level14Paradise",
            code = "LEVEL 14",
            nameTr = "Cennet · Kızıl Orman",
            nameEn = "Paradise · Crimson Forest",
            hazardTr = "Sınıf 5 · Memetik",
            hazardEn = "Class 5 · Cognitohazard",
            ruleTr = "Kızıl ormanın büyüsüne ve şarkılara kapılmayın! Badem Suyu hipnozu kırar.",
            ruleEn = "Do not let the crimson forest entrance you—Almond Water breaks the trance.",
            accentHex = 0xFFE8486A,
            isSafe = false,
            isExtreme = true,
            entities = listOf(ENT_SKIN_STEALER, ENT_BACTERIA),
            hasOpenSky = true
        ),
        // 14: Level 18 — Memories / Daycare
        LevelInfo(
            id = 14,
            wireName = "Level18Memories",
            code = "LEVEL 18",
            nameTr = "Anılar · Kreş",
            nameEn = "Memories · Daycare",
            hazardTr = "Sınıf 1 · Dostane",
            hazardEn = "Class 1 · Safe",
            ruleTr = "Peluş Dinozor dosttur; nostaljik pişmanlık fısıltılarına takılmadan çıkışa yürüyün.",
            ruleEn = "The Plush Dino is friendly; shrug off regret whispers and rest safely here.",
            accentHex = 0xFFF2C894,
            isSafe = true,
            isExtreme = false,
            entities = listOf(ENT_PLUSH_DINO)
        ),
        // 15: Level 52 — School Halls
        LevelInfo(
            id = 15,
            wireName = "Level52School",
            code = "LEVEL 52",
            nameTr = "Okul Koridorları",
            nameEn = "School Halls",
            hazardTr = "Sınıf 1 · Retro",
            hazardEn = "Class 1 · Classic",
            ruleTr = "Açık sınıfları ve dolapları arayın; konfetili kapılara yaklaşmayın.",
            ruleEn = "Search classrooms and lockers for supplies; steer clear of confetti-covered doors.",
            accentHex = 0xFF7CA0C4,
            isSafe = true,
            isExtreme = false,
            entities = listOf(ENT_PARTYGOER, ENT_SKIN_STEALER)
        ),
        // 16: Level 69 — Road Trip of Affliction
        LevelInfo(
            id = 16,
            wireName = "Level69RoadTrip",
            code = "LEVEL 69",
            nameTr = "Sisli Otoyol",
            nameEn = "Road Trip of Affliction",
            hazardTr = "Belirsiz · Sisli",
            hazardEn = "Pending · Foggy",
            ruleTr = "Sisli bariyerlerin arasında araç enkazlarına siper alın; gökyüzünden gelenlere dikkat!",
            ruleEn = "Take cover near parked car wrecks between barrier walls and avoid thick road fog.",
            accentHex = 0xFFD8A838,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_SMILER, ENT_BACTERIA),
            hasOpenSky = true
        ),
        // 17: Level 94 — Motion / Toy Town
        LevelInfo(
            id = 17,
            wireName = "Level94Motion",
            code = "LEVEL 94",
            nameTr = "Hareket · Oyuncak Kasaba",
            nameEn = "Motion · Toy Town",
            hazardTr = "Sınıf 3 · Gece Tehlikesi",
            hazardEn = "Class 3 · Day/Night",
            ruleTr = "Gündüz sakin ama gece çökünce Animasyonlar saldırır! Tüplü TV'lere bakmayın.",
            ruleEn = "Calm by day, lethal by night! Never stare into static CRT televisions.",
            accentHex = 0xFF64C968,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_SKIN_STEALER, ENT_PARTYGOER),
            hasOpenSky = true
        ),
        // 18: Level 97 — The Lighthouse
        LevelInfo(
            id = 18,
            wireName = "Level97Lighthouse",
            code = "LEVEL 97",
            nameTr = "Deniz Feneri Adası",
            nameEn = "The Lighthouse",
            hazardTr = "Sınıf 3 · Fener Işını",
            hazardEn = "Class 3 · Lethal Beam",
            ruleTr = "Mezar taşlarının arkasına siper alın; Gulyabaniler sizi ışığa kilitlemesin.",
            ruleEn = "Use gravestones for cover; don't let Ghouls pin you under the sweeping beam.",
            accentHex = 0xFFDDE6EE,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_SKIN_STEALER, ENT_HOUND),
            hasOpenSky = true
        ),
        // 19: Level 188 — Courtyard of Windows
        LevelInfo(
            id = 19,
            wireName = "Level188Courtyard",
            code = "LEVEL 188",
            nameTr = "Pencereler Avlusu",
            nameEn = "Courtyard of Windows",
            hazardTr = "Sınıf 5 · Tuzak Avlu",
            hazardEn = "Class 5 · Deadly Atrium",
            ruleTr = "Karanlık pencerelerin ardındaki gölgelere bakmayın; merkez ahşap çembere basmayın.",
            ruleEn = "Do not stare at silhouettes behind dark windows or step on the center ring.",
            accentHex = 0xFFB8C9D8,
            isSafe = false,
            isExtreme = true,
            entities = listOf(ENT_SKIN_STEALER, ENT_SMILER)
        ),
        // 20: Level 906 — The Cygnus Archive
        LevelInfo(
            id = 20,
            wireName = "Level906Archive",
            code = "LEVEL 906",
            nameTr = "Cygnus Arşivi",
            nameEn = "The Cygnus Archive",
            hazardTr = "Sınıf 1 · Kutsal Kütüphane",
            hazardEn = "Class 1 · Sanctuary",
            ruleTr = "Sessizliğe ve nezakete uyun; Blanche'ın arşivinde akıl sağlığı ve can yenilenir.",
            ruleEn = "Respect the archive's etiquette—Blanche's astral library gently restores sanity.",
            accentHex = 0xFFD4AF4E,
            isSafe = true,
            isExtreme = false,
            entities = listOf(ENT_PLUSH_DINO)
        ),
        // 21: Level Fun =)
        LevelInfo(
            id = 21,
            wireName = "LevelFun",
            code = "LEVEL FUN =)",
            nameTr = "Eğlence Seviyesi =)",
            nameEn = "Level Fun =)",
            hazardTr = "Sınıf 5 · Tuzak Parti!",
            hazardEn = "Class 5 · Party Trap!",
            ruleTr = "Neşeli =) notlara güvenmeyin! Balonlara dokunmayın, Parti Katılımcılarından saklanın.",
            ruleEn = "Ignore cheerful =) notes! Never touch balloons and hide from Partygoers.",
            accentHex = 0xFFFF5A68,
            isSafe = false,
            isExtreme = true,
            entities = listOf(ENT_PARTYGOER)
        ),
        // 22: Level ! — Run For Your Life!
        LevelInfo(
            id = 22,
            wireName = "LevelRun",
            code = "LEVEL !",
            nameTr = "Canını Kurtarmak İçin Koş!",
            nameEn = "Run For Your Life!",
            hazardTr = "Sınıf 5 · ÖLÜM KORİDORU",
            hazardEn = "Class 5 · CHASE!",
            ruleTr = "DURMA! Devrilmiş sedyelerden sıyrıl, enerji içeceklerini al ve yeşil ÇIKIŞ kapısına koş!",
            ruleEn = "NEVER STOP! Dodge gurneys, grab Almond Water boosts, and reach the green EXIT!",
            accentHex = 0xFFFF2424,
            isSafe = false,
            isExtreme = true,
            entities = listOf(ENT_SMILER, ENT_HOUND, ENT_BACTERIA, ENT_PARTYGOER)
        ),
        // 23: The End (Level 601)
        LevelInfo(
            id = 23,
            wireName = "LevelTheEnd",
            code = "THE END",
            nameTr = "Son · Sahte Kütüphane (601)",
            nameEn = "The End · Library (601)",
            hazardTr = "Bilinmeyen · Tuzak",
            hazardEn = "Unknown · Loop Trap",
            ruleTr = "Sessizliğe aldanmayın. Gerçek terminali ve şifreli çıkışları bulup Seviye 3999'a ulaşın.",
            ruleEn = "Ignore false escape doors. Locate the humming CRT terminals to unlock Level 3999.",
            accentHex = 0xFF3CFF7A,
            isSafe = false,
            isExtreme = false,
            entities = listOf(ENT_BACTERIA)
        ),
        // 24: Level 3999 — The True Ending
        LevelInfo(
            id = 24,
            wireName = "Level3999Arcade",
            code = "LEVEL 3999",
            nameTr = "Gerçek Son · Neon Atari",
            nameEn = "The True Ending · Arcade",
            hazardTr = "Sınıf 0 · Gerçek Çıkış",
            hazardEn = "Class 0 · True Exit",
            ruleTr = "Tebrikler! Düşman yok. Neon atari salonunun keyfini çıkarın ve cam çıkış kapılarına yürüyün.",
            ruleEn = "No hostile entities here! Enjoy the retro neon arcade and walk to the exit doors.",
            accentHex = 0xFFFF3EA5,
            isSafe = true,
            isExtreme = false,
            entities = emptyList()
        )
    )

    val ENTITIES: List<EntityInfo> = listOf(
        EntityInfo(
            id = ENT_BACTERIA,
            wireName = "Bacteria",
            nameTr = "Bakteri (Tel Gölge)",
            nameEn = "Bacteria (Wireframe)",
            threatTr = "YÜKSEK · SESE DUYARLI",
            threatEn = "HIGH · SOUND HUNTER",
            descTr = "Uzun, bükülmüş tel gövdesiyle koridorlarda titreşerek dolaşır. Koşma ve sigorta seslerini uzak mesafeden duyar.",
            descEn = "Tall twisted shadow limbs twitching through halls. Detects sprinting footsteps and breaker clunks from afar.",
            counterplayTr = "Eğilerek sessiz ilerle, köşeleri dönüp görüş hattını kes ve fenerini kısa süreli kapatarak izini kaybettir.",
            counterplayEn = "Crouch to stay silent, break line of sight around sharp corners, and briefly cut your flashlight.",
            accentHex = 0xFFE0483A,
            isFriendly = false,
            habitatCodes = "L0 · L2 · L6 · L7 · L8 · L14 · L69 · L! · END"
        ),
        EntityInfo(
            id = ENT_SMILER,
            wireName = "Smiler",
            nameTr = "Gülümseyen (Smiler)",
            nameEn = "Smiler",
            threatTr = "ÇOK YÜKSEK · IŞIKTA GERİLER",
            threatEn = "SEVERE · LIGHT-SENSITIVE",
            descTr = "Zifiri karanlıkta yalnızca parlayan gözleri ve geniş gülümsemesi görünür. Kovalama sırasında hızla yaklaşır.",
            descEn = "Only glowing eyes and a floating grin are visible in the dark. Surges forward rapidly once engaged.",
            counterplayTr = "ASLA sırtını dönüp koşma! Fenerini doğrudan gözlerine tut (16m içinde geri çekilir) ve yavaşça geri yürü.",
            counterplayEn = "NEVER turn your back and run! Aim your flashlight straight at its eyes (repels within 16m) and back away slowly.",
            accentHex = 0xFFE87A30,
            isFriendly = false,
            habitatCodes = "L1 · L2 · L3 · L5 · L6 · L9 · L69 · L188 · L!"
        ),
        EntityInfo(
            id = ENT_HOUND,
            wireName = "Hound",
            nameTr = "Tazı (Hound)",
            nameEn = "Hound",
            threatTr = "ÖLÜMCÜL · EN HIZLI AVCI",
            threatEn = "LETHAL · FASTEST HUNTER",
            descTr = "Dört ayak üzerinde korkunç bir hızla (4.85 m/s) saldırır. Uzun düz koridorlarda açık hedef olursanız kurtulmak zordur.",
            descEn = "Lopes on all fours at extreme speed (4.85 m/s). Being caught in long straight corridors leaves little room to outrun it.",
            counterplayTr = "Düz hatlarda kaçmaya çalışma; duvar/direk arkalarına kırarak izini boz, önceden duyduğun hırıltılara karşı sessiz geç.",
            counterplayEn = "Avoid straight-line footraces—cut tightly behind pillars and corners, and crouch past early growling audio cues.",
            accentHex = 0xFFFF4D4D,
            isFriendly = false,
            habitatCodes = "L1 · L3 · L4 · L5 · L8 · L9 · L11 · L97 · L!"
        ),
        EntityInfo(
            id = ENT_PARTYGOER,
            wireName = "Partygoer",
            nameTr = "Parti Katılımcısı (=))",
            nameEn = "Partygoer (=))",
            threatTr = "YÜKSEK · PUSU & TUZAK",
            threatEn = "HIGH · AMBUSH TRAP",
            descTr = "Sarı maskeli ve gülen yüzlü bu varlıklar konfetili koridorlarda ve =) yazılı sahte notlarla kurbanlarını tuzağa çeker.",
            descEn = "Bright smiling silhouettes lurking near confetti rooms, using cheerful '=)' notes and balloons to lure wanderers.",
            counterplayTr = "Hızları düşüktür ancak köşelerde pusu kurarlar. Balonlardan ve =) mesajlarından uzak durup geniş dönerek geç.",
            counterplayEn = "Relatively slow but deadly in tight dead ends. Ignore balloons and '=)' signs and kite them around wide loops.",
            accentHex = 0xFFFF5A68,
            isFriendly = false,
            habitatCodes = "L52 · L94 · FUN =) · L!"
        ),
        EntityInfo(
            id = ENT_SKIN_STEALER,
            wireName = "SkinStealer",
            nameTr = "Deri Hırsızı",
            nameEn = "Skin-Stealer",
            threatTr = "YÜKSEK · TAKLİTÇİ AVCI",
            threatEn = "HIGH · STALKER MIMIC",
            descTr = "İnsan siluetini taklit ederek karanlık koridorlarda ve pencere kenarlarında sessizce sizi takip eder (3.90 m/s).",
            descEn = "Mimics human posture to stalk explorers quietly through dim halls, hotels, and fog-soaked suburbs (3.90 m/s).",
            counterplayTr = "Tek başına yürüyen siluetlere güvenme; pusuladaki takım işaretlerini kontrol et ve ping ile kimlik doğrula.",
            counterplayEn = "Never trust lone silhouettes—cross-check teammate blips on your radar/compass and verify with Quick Pings.",
            accentHex = 0xFFC98A55,
            isFriendly = false,
            habitatCodes = "L1 · L3 · L5 · L7 · L9 · L14 · L52 · L94 · L97 · L188"
        ),
        EntityInfo(
            id = ENT_PLUSH_DINO,
            wireName = "PlushDino",
            nameTr = "Peluş Dinozor",
            nameEn = "The Plush Dino",
            threatTr = "DOSTANE · ŞİFA & REHBER",
            threatEn = "FRIENDLY · HEAL & GUIDE",
            descTr = "Seviye 18 ve Cygnus Arşivi'nde yaşayan koruyucu maskot. Oyunculara saldırmaz; yakınınızda nazikçe eşlik eder.",
            descEn = "A protective plush mascot inhabiting Level 18 and the Cygnus Archive. Non-hostile and gently accompanies wanderers.",
            counterplayTr = "Yanına yaklaş! 6m içinde kaldığında akıl sağlığını (+6/sn) ve canını (+2.5/sn) hızla yeniler.",
            counterplayEn = "Stay close when stressed! Standing within 6m steadily restores sanity (+6/s) and health (+2.5/s).",
            accentHex = 0xFF6FE08A,
            isFriendly = true,
            habitatCodes = "L18 · L906"
        )
    )

    val SAFE_COUNT: Int = ALL.count { it.isSafe }
    val HAZARDOUS_COUNT: Int = ALL.count { !it.isSafe && !it.isExtreme }
    val EXTREME_COUNT: Int = ALL.count { it.isExtreme }

    fun get(id: Int): LevelInfo {
        val idx = ((id % ALL.size) + ALL.size) % ALL.size
        return ALL[idx]
    }

    fun fromWire(name: String?): LevelInfo? =
        if (name.isNullOrEmpty() || name == "null") null
        else ALL.firstOrNull { it.wireName == name }

    fun getEntity(id: Int): EntityInfo =
        ENTITIES.getOrElse(id) { ENTITIES.first() }
}
