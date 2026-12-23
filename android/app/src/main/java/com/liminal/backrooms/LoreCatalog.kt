package com.liminal.backrooms

data class LoreNoteItem(
    val id: Int,
    val code: String,
    val titleTr: String,
    val bodyTr: String,
    val titleEn: String,
    val bodyEn: String
)

/**
 * Exact bilingual mirror of crates/backrooms-core/src/lore.rs (ids 0..7).
 */
object LoreCatalog {
    val NOTES: List<LoreNoteItem> = listOf(
        LoreNoteItem(
            id = 0,
            code = "ASYNC-001",
            titleTr = "İlk Kayıt · Sarı Koridor",
            bodyTr = "Saat kaç bilmiyorum. Halı ayakların altında hafifçe ıslak, sanki tavan haftalar önce su basmış gibi. Floresanların 60 Hz uğultusu hiç durmuyor. Bir kapı açtım; aynı odaya çıktım. Arkadaşıma seslendim ama yankı kendi sesime benzemiyordu.",
            titleEn = "Log 001 · Yellow Corridor",
            bodyEn = "I lost track of time hours ago. The carpet squishes faintly underfoot as if flooded weeks back. The 60 Hz fluorescent hum never stops. I opened a door and stepped into the same room. I called for my partner, and the echo didn't sound like my voice."
        ),
        LoreNoteItem(
            id = 1,
            code = "ASYNC-014",
            titleTr = "Fener Kuralı",
            bodyTr = "Eğer koridorun sonunda karanlık bir boşluk görürsen ve o boşluk sana gülümsüyorsa KOŞMA. Fenerini doğrudan gözlerine tut ve geri geri yürü. Pil bitmeden buradan çık, çünkü karanlıkta çok hızlı hareket ediyor.",
            titleEn = "The Flashlight Rule",
            bodyEn = "If you see a pitch-black gap at the end of a hall and it smiles back, DO NOT RUN. Aim your beam directly into its eyes and back away slowly. Leave before your battery dies—in the dark, it moves faster than you can breathe."
        ),
        LoreNoteItem(
            id = 2,
            code = "MEGALOG-07",
            titleTr = "Badem Suyu Notu",
            bodyTr = "Mavi tenekelerde bulduğumuz sıvı tatlı badem kokuyor. Bir yudum bile baş dönmesini ve fısıltıları bastırıyor. Sakın sıcak ya da bulanık olanı içmeyin. Soğuk kutuları ekiple paylaşın.",
            titleEn = "Almond Water Ration",
            bodyEn = "The liquid in the cyan cans smells faintly of sweet almonds. Even a sip quiets the dizziness and the low whispers. Never drink from a warm or cloudy can. Share the cold ones with your squad."
        ),
        LoreNoteItem(
            id = 3,
            code = "ASYNC-022",
            titleTr = "Sektör Sigortaları",
            bodyTr = "Asansör kapısı kendiliğinden açılmıyor. Her bölgede üç adet pirinç sigorta kutusu var. Üçünü de indirdiğinde yeşil gösterge yanıyor. Dikkat et: sigorta sesi koridorlarda yankılanıyor ve 'O' sesi duyuyor.",
            titleEn = "Sector Breakers",
            bodyEn = "The service elevator stays dead until all three brass fuse boxes in the sector are flipped. Once the indicator turns green, move together. Warning: breaker clunks echo down the halls, and IT hears them."
        ),
        LoreNoteItem(
            id = 4,
            code = "POOL-03",
            titleTr = "Turkuaz Sessizlik",
            bodyTr = "Bazen sarı duvarların arkasında seramik bir eşik beliriyor. Su ılık, hava klor kokuyor ve floresan uğultusu yerini huzurlu bir yankıya bırakıyor. Burada zihnin toparlanır ama fazla oyalanma; çıkış yolu derinlerde.",
            titleEn = "Turquoise Silence",
            bodyEn = "Sometimes behind the yellow wallpaper, ceramic tile appears. The water is warm, the air smells faintly of chlorine, and the hum fades into calm echo. Your mind heals here, yet don't linger forever."
        ),
        LoreNoteItem(
            id = 5,
            code = "PIPE-19",
            titleTr = "Boru Düşleri",
            bodyTr = "Kırmızı acil lambalarının altında borular nefes alır gibi titriyor. Eğilerek yürü; metal ızgaralarda koşarsan ses tüm tünele yayılıyor. Bir ekip arkadaşımız burada yeşil çubuk ışık bıraktı, hala takip ediyoruz.",
            titleEn = "Pipe Dreams",
            bodyEn = "Beneath the amber emergency bulbs the pipes tremble as if breathing. Stay crouched; sprinting across steel grates rings through the entire tunnel. A teammate dropped a green glowstick ahead—we are still following it."
        ),
        LoreNoteItem(
            id = 6,
            code = "FIELD-41",
            titleTr = "Yol İşaretleri",
            bodyTr = "Harita gerçekten sonsuz. Kuzeye bir kilometre yürüdük ve duvar kağıdındaki leke deseni asla tekrarlanmadı. Kesişimlere mutlaka çubuk ışık bırakın ve pusulada takım işaretlerini kontrol edin.",
            titleEn = "Breadcrumb Protocol",
            bodyEn = "The map really never ends. We walked a kilometer north and the damp wallpaper stains never repeated once. Drop glowsticks at major forks and keep checking teammate markers on your compass."
        ),
        LoreNoteItem(
            id = 7,
            code = "TAPE-88",
            titleTr = "Siyah Siluet",
            bodyTr = "Önce uzun bir gölge sandık. Sonra kablo gibi bükülmüş bacakları titreyerek duvarın köşesinden çıktı. Çığlığı eski bir teyp bandının ters çevrilmesi gibiydi. Birimiz düştü ama geride bırakmadık.",
            titleEn = "The Wireframe Figure",
            bodyEn = "At first we mistook it for a pillar shadow. Then limbs twisted like rusted wire jittered around the corner. Its shriek sounded like reversed cassette tape. One of us went down—we did not leave him behind."
        )
    )

    fun get(id: Int): LoreNoteItem {
        val idx = ((id % NOTES.size) + NOTES.size) % NOTES.size
        return NOTES[idx]
    }
}
