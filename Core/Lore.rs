//! Deterministic bilingual found-footage lore notes discovered across the infinite Backrooms.

#[derive(Clone, Copy, Debug)]
pub struct LoreNote {
    pub id: u16,
    pub code: &'static str,
    pub title_tr: &'static str,
    pub body_tr: &'static str,
    pub title_en: &'static str,
    pub body_en: &'static str,
}

pub const LORE_NOTES: &[LoreNote] = &[
    LoreNote {
        id: 0,
        code: "ASYNC-001",
        title_tr: "İlk Kayıt · Sarı Koridor",
        body_tr: "Saat kaç bilmiyorum. Halı ayakların altında hafifçe ıslak, sanki tavan haftalar önce su basmış gibi. Floresanların 60 Hz uğultusu hiç durmuyor. Bir kapı açtım; aynı odaya çıktım. Arkadaşıma seslendim ama yankı kendi sesime benzemiyordu.",
        title_en: "Log 001 · Yellow Corridor",
        body_en: "I lost track of time hours ago. The carpet squishes faintly underfoot as if flooded weeks back. The 60 Hz fluorescent hum never stops. I opened a door and stepped into the same room. I called for my partner, and the echo didn't sound like my voice.",
    },
    LoreNote {
        id: 1,
        code: "ASYNC-014",
        title_tr: "Fener Kuralı",
        body_tr: "Eğer koridorun sonunda karanlık bir boşluk görürsen ve o boşluk sana gülümsüyorsa KOŞMA. Fenerini doğrudan gözlerine tut ve geri geri yürü. Pil bitmeden buradan çık, çünkü karanlıkta çok hızlı hareket ediyor.",
        title_en: "The Flashlight Rule",
        body_en: "If you see a pitch-black gap at the end of a hall and it smiles back, DO NOT RUN. Aim your beam directly into its eyes and back away slowly. Leave before your battery dies—in the dark, it moves faster than you can breathe.",
    },
    LoreNote {
        id: 2,
        code: "MEGALOG-07",
        title_tr: "Badem Suyu Notu",
        body_tr: "Mavi tenekelerde bulduğumuz sıvı tatlı badem kokuyor. Bir yudum bile baş dönmesini ve fısıltıları bastırıyor. Sakın sıcak ya da bulanık olanı içmeyin. Soğuk kutuları ekiple paylaşın.",
        title_en: "Almond Water Ration",
        body_en: "The liquid in the cyan cans smells faintly of sweet almonds. Even a sip quiets the dizziness and the low whispers. Never drink from a warm or cloudy can. Share the cold ones with your squad.",
    },
    LoreNote {
        id: 3,
        code: "ASYNC-022",
        title_tr: "Sektör Sigortaları",
        body_tr: "Asansör kapısı kendiliğinden açılmıyor. Her bölgede üç adet pirinç sigorta kutusu var. Üçünü de indirdiğinde yeşil gösterge yanıyor. Dikkat et: sigorta sesi koridorlarda yankılanıyor ve 'O' sesi duyuyor.",
        title_en: "Sector Breakers",
        body_en: "The service elevator stays dead until all three brass fuse boxes in the sector are flipped. Once the indicator turns green, move together. Warning: breaker clunks echo down the halls, and IT hears them.",
    },
    LoreNote {
        id: 4,
        code: "POOL-03",
        title_tr: "Turkuaz Sessizlik",
        body_tr: "Bazen sarı duvarların arkasında seramik bir eşik beliriyor. Su ılık, hava klor kokuyor ve floresan uğultusu yerini huzurlu bir yankıya bırakıyor. Burada zihnin toparlanır ama fazla oyalanma; çıkış yolu derinlerde.",
        title_en: "Turquoise Silence",
        body_en: "Sometimes behind the yellow wallpaper, ceramic tile appears. The water is warm, the air smells faintly of chlorine, and the hum fades into calm echo. Your mind heals here, yet don't linger forever.",
    },
    LoreNote {
        id: 5,
        code: "PIPE-19",
        title_tr: "Boru Düşleri",
        body_tr: "Kırmızı acil lambalarının altında borular nefes alır gibi titriyor. Eğilerek yürü; metal ızgaralarda koşarsan ses tüm tünele yayılıyor. Bir ekip arkadaşımız burada yeşil çubuk ışık bıraktı, hala takip ediyoruz.",
        title_en: "Pipe Dreams",
        body_en: "Beneath the amber emergency bulbs the pipes tremble as if breathing. Stay crouched; sprinting across steel grates rings through the entire tunnel. A teammate dropped a green glowstick ahead—we are still following it.",
    },
    LoreNote {
        id: 6,
        code: "FIELD-41",
        title_tr: "Yol İşaretleri",
        body_tr: "Harita gerçekten sonsuz. Kuzeye bir kilometre yürüdük ve duvar kağıdındaki leke deseni asla tekrarlanmadı. Kesişimlere mutlaka çubuk ışık bırakın ve pusulada takım işaretlerini kontrol edin.",
        title_en: "Breadcrumb Protocol",
        body_en: "The map really never ends. We walked a kilometer north and the damp wallpaper stains never repeated once. Drop glowsticks at major forks and keep checking teammate markers on your compass.",
    },
    LoreNote {
        id: 7,
        code: "TAPE-88",
        title_tr: "Siyah Siluet",
        body_tr: "Önce uzun bir gölge sandık. Sonra kablo gibi bükülmüş bacakları titreyerek duvarın köşesinden çıktı. Çığlığı eski bir teyp bandının ters çevrilmesi gibiydi. Birimiz düştü ama geride bırakmadık.",
        title_en: "The Wireframe Figure",
        body_en: "At first we mistook it for a pillar shadow. Then limbs twisted like rusted wire jittered around the corner. Its shriek sounded like reversed cassette tape. One of us went down—we did not leave him behind.",
    },
];

pub fn get_lore_note(id: u16) -> &'static LoreNote {
    let idx = (id as usize) % LORE_NOTES.len();
    &LORE_NOTES[idx]
}
