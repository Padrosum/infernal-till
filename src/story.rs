//! Hikâye: Janlonala'ya düşen sıradan bir insanın cezası satış.
//! Arka plan "Yeni Yaratılış" (Padrosum/Padrosum): Janlon varlık, Janlonala
//! onun karşıtı yokluk; Lucifer göklerden sürülünce Janlonala'yı gölgede kurdu.
//!
//! Oyuncuya üç yoldan verilir:
//! - önsöz kartları (yeni oyunda, menüden sonra),
//! - her günün başında bir ziyaretçinin konuşması (saat durur, Boşluk/Enter ilerletir),
//! - gün içinde müşterilerin ağzından kaçan dedikodular (günle açılır).

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::lang::Lang;
use crate::rules::CustomerKind;
use crate::sound::{Cue, Sfx};
use crate::{DayOver, ShopRes, Speech};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Kind(CustomerKind),
    /// Dükkânın sahibi, gece toptancısı, haraç defteri.
    Mammon,
    /// Bastığı yerde çiçek açan yabancı.
    Stranger,
    /// Oyuncunun iç sesi.
    You,
}

impl Who {
    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Who::Kind(k), _) => lang.customer(k),
            (Who::Mammon, _) => "Mammon",
            (Who::Stranger, Lang::Tr) => "Yabancı",
            (Who::Stranger, Lang::En) => "Stranger",
            (Who::You, Lang::Tr) => "Sen",
            (Who::You, Lang::En) => "You",
        }
    }
}

pub struct Line {
    pub who: Who,
    pub tr: &'static str,
    pub en: &'static str,
}

const fn l(who: Who, tr: &'static str, en: &'static str) -> Line {
    Line { who, tr, en }
}

use CustomerKind as K;
use Who::{Kind, Mammon, Stranger, You};

/// Kızıl Ay sabahı iç ses: günün kuralını söyler.
pub const BLOOD_MOON: (&str, &str) = (
    "Gök kan rengi. Kızıl Ay doğdu: bugün herkes telaşlı, zamma çabuk razı olur. Ama kürelere dikkat; sahtesi bol.",
    "The sky is the color of blood. The Red Moon has risen: everyone is in a hurry today and agrees to a markup quickly. But watch the orbs; fakes are everywhere.",
);

/// Hikâyenin sonu: Yabancı döner. Dürüst satıcıya kapıyı açar (son satır seçim).
pub const STRANGER_OFFER: &[Line] = &[
    l(Stranger, "Korkma. Yine ben.", "Fear not. It is me again."),
    l(You, "Kükürdün arasından yine bir çiçek açtı.", "Another flower opened in the sulphur."),
    l(
        Stranger,
        "Seni izledim. Kimseyi kandırmadın, kimseye kanmadın. Bu tezgâhta bunu başaran az olur.",
        "I watched you. You cheated no one, and no one cheated you. Few manage that at this counter.",
    ),
    l(
        Stranger,
        "Kapı açık. Benimle gelebilirsin. Ya da kalırsın; tezgâh seni bekler, Mammon da.",
        "The door is open. You can come with me. Or stay; the counter waits for you, and so does Mammon.",
    ),
];

/// Kalmayı seçince.
pub const STRANGER_STAY: &[Line] = &[
    l(You, "Kalıyorum. Burada daha işim var.", "I'm staying. I still have work here."),
    l(
        Stranger,
        "Öyle olsun. Bahçenin kapısı kapanmaz; ben yine gelirim.",
        "So be it. The garden's door does not close; I will come again.",
    ),
    l(
        Mammon,
        "Akıllıca. Ama bil: kotan bundan sonra her gün daha da büyüyecek. Ebediyen bir vadedir.",
        "Wise. But know this: from now on your quota grows faster every day. Forever is a payment term.",
    ),
];

/// Dürüst kalmayan satıcıya Yabancı kapıyı açmaz; 8 gün sonra yine gelir.
pub const STRANGER_FALLEN: &[Line] = &[
    l(Stranger, "Korkma. Yine ben.", "Fear not. It is me again."),
    l(
        Stranger,
        "Sana ne demiştim? Kimseyi kandırma, kimseye kanma.",
        "What did I tell you? Cheat no one, let no one cheat you.",
    ),
    l(
        You,
        "Zamlar, sahte küreler. Mammon'un defterinde hepsi yazıyor.",
        "The markups, the fake orbs. It is all in Mammon's ledger.",
    ),
    l(
        Stranger,
        "Kapı bugün açılmayacak. Sekiz gün sonra yine geleceğim. O zamana kadar insan kal.",
        "The door will not open today. I will come again in eight days. Stay human until then.",
    ),
    l(
        Mammon,
        "Duydun. Sen bendesin. Kota her gün büyüyecek.",
        "You heard him. You are mine. The quota grows every day.",
    ),
];

/// Hikâyeden sonraki sabahlar: dönüşümlü ziyaretçiler.
pub const VISITS: &[&[Line]] = &[
    &[
        l(
            Mammon,
            "Hikâye bitti mi sandın? Benim defterimde ebediyen daha yeni başlıyor.",
            "Did you think the story was over? In my ledger, forever has only just begun.",
        ),
        l(Mammon, "Kota bugün de büyüdü. Haracı unutma.", "The quota grew again today. Don't forget the tribute."),
    ],
    &[
        l(
            Kind(K::Glutton),
            "Baal hâlâ bekliyor, satıcı. Kotan zorlaştıkça beni hatırlarsın.",
            "Baal is still waiting, shopkeeper. The harder your quota gets, the more you'll think of me.",
        ),
        l(You, "Bazı pazarlıklar yapılmaz.", "Some deals are never made."),
    ],
    &[
        l(
            Kind(K::Accountant),
            "Dosyanda yeni bir sayfa açtım. Başlığı: uzun süreli.",
            "I opened a new page in your file. The heading: long term.",
        ),
        l(
            Kind(K::Accountant),
            "Burada uzun süreli olanlar ya müdür olur ya kazan odunu.",
            "Long-termers here either become managers or cauldron firewood.",
        ),
    ],
    &[
        l(
            Kind(K::RedDemon),
            "Gökte yine kan yağacakmış. Göksel Savaş'tan beri böyle sabahları sevmem.",
            "They say it will rain blood again. I haven't liked mornings like this since the War in Heaven.",
        ),
        l(Kind(K::RedDemon), "Kavanozum hazır olsun, satıcı.", "Have my jar ready, shopkeeper."),
    ],
    &[
        l(
            Kind(K::Hooded),
            "Azazel yeni küreler ördü. Kusurları daha ince.",
            "Azazel has woven new orbs. Their flaws are finer.",
        ),
        l(Kind(K::Hooded), "Gözünü dört aç.", "Keep your eyes open."),
    ],
    &[
        l(
            Kind(K::Skeleton),
            "Benden önce bu tezgâhta biri vardı. Yabancıyla gitti. Bir daha görmedim.",
            "Someone worked this counter before you. Left with the Stranger. I never saw them again.",
        ),
        l(You, "Kapı hep açık mıydı?", "Was the door always open?"),
        l(Kind(K::Skeleton), "Yalnız bakmasını bilene.", "Only to those who knew how to look."),
    ],
];

/// Gidince: bitiş kartları (son kart kan renginde).
pub const EPILOGUE: &[(&str, &str)] = &[
    (
        "Yabancı tezgâhın kapağını kaldırdı. Arkasında kükürt yoktu.",
        "The Stranger lifted the counter flap. There was no sulphur behind it.",
    ),
    (
        "Yürüdün. Bastığın her yerde, onunkinde olduğu gibi, küçük bir çiçek açtı.",
        "You walked. Wherever you stepped, as wherever he stepped, a small flower opened.",
    ),
    (
        "Arkanda Mammon'un defteri kapandı. Hesabında tek satır kaldı: ödendi.",
        "Behind you Mammon's ledger closed. One line remained on your account: paid.",
    ),
    (
        "Janlon'un ışığı, uzun zamandır ilk kez, yüzüne değdi.",
        "The light of Janlon touched your face, for the first time in a long while.",
    ),
    ("Korkma, dedi. Korkmadın.", "Fear not, he said. You did not."),
    ("SON · BAHÇE", "THE END · THE GARDEN"),
];

/// Bugünün sabah konuşması ve sonunda seçim olup olmadığı.
pub fn morning(shop: &crate::rules::Shop) -> (&'static [Line], bool) {
    let day = shop.day;
    if crate::rules::stranger_day(day) {
        if shop.honest() { (STRANGER_OFFER, true) } else { (STRANGER_FALLEN, false) }
    } else if day > crate::rules::STORY_DAYS {
        (VISITS[(day as usize) % VISITS.len()], false)
    } else {
        (beat(day), false)
    }
}

/// Yeni oyunun önsöz kartları.
pub const PROLOGUE: &[(&str, &str)] = &[
    ("Öldün.", "You died."),
    (
        "Ne iyi bir insandın ne de kötü. Sıradan biriydin: bir sabah kalktın, bir akşam kalkamadın.",
        "You were neither good nor wicked. Just someone: one morning you got up, one evening you didn't.",
    ),
    (
        "Varlıktan, Janlon'dan koptun. Düştüğün yer onun karşıtı: yokluğun ülkesi, Janlonala.",
        "You came loose from Being, from Janlon. You fell into its opposite: the land of nothing, Janlonala.",
    ),
    (
        "Lucifer burayı göklerden sürüldüğü gün gölgenin içinde kurdu. İnsanlara hep aynı adı taktı: topraktan olup yıldızlara uzanan hayvanlar.",
        "Lucifer built it in the shadow the day he was cast out of the heavens. He always called humans the same thing: animals of dust reaching for the stars.",
    ),
    (
        "Ateş bekliyordun, kazan, zincir. Kapıda bir muhasebeci iblis dosyana baktı ve damgasını bastı:",
        "You expected fire, a cauldron, chains. At the gate an accountant demon glanced at your file and stamped it:",
    ),
    ("CEZASI: SATIŞ", "SENTENCE: SALES"),
];

/// Gün başı konuşmaları. 8. günden sonrası şimdilik açık uçlu.
pub fn beat(day: u32) -> &'static [Line] {
    match day {
        1 => {
            const L: &[Line] = &[
                l(
                    Kind(K::Accountant),
                    "Hoş geldin. Dosyan burada: sıradan insan, sıradan günahlar. Ne kazana layıksın ne bahçeye.",
                    "Welcome. Your file is here: ordinary human, ordinary sins. Fit for neither the cauldron nor the garden.",
                ),
                l(
                    Kind(K::Accountant),
                    "Bu yüzden tezgâh. Müşteri gelir, ne istediğini söyler, verirsin. Kotayı doldurursun. Ebediyen.",
                    "Hence the counter. A customer comes, says what they want, you hand it over. You meet the quota. Forever.",
                ),
                l(You, "Ebediyen mi?", "Forever?"),
                l(
                    Kind(K::Accountant),
                    "Mammon'un defterinde ebediyen bir vadedir. Üç kez kotayı kaçırırsan vaden kazana çevrilir. Kolay gelsin.",
                    "In Mammon's ledger, forever is a payment term. Miss the quota three times and your term converts to the cauldron. Good luck.",
                ),
            ];
            L
        }
        2 => {
            const L: &[Line] = &[
                l(
                    Mammon,
                    "Ben Mammon. Gece toptancın, haraç defterin, bu dükkânın sahibi.",
                    "I am Mammon. Your night wholesaler, your tribute ledger, the owner of this shop.",
                ),
                l(
                    Mammon,
                    "Janlonala'da her şeyin bir fiyatı var. Ruhun bile. Özellikle ruhun.",
                    "Everything in Janlonala has a price. Even your soul. Especially your soul.",
                ),
                l(
                    Mammon,
                    "Bir de o küçük imp var. Tezgâhına dadanırsa kov. Çaldığını senin hesabına yazarım.",
                    "And there is that little imp. If it raids your counter, shoo it. Whatever it steals goes on your tab.",
                ),
            ];
            L
        }
        3 => {
            const L: &[Line] = &[
                l(
                    Kind(K::RedDemon),
                    "Bu gece Kızıl Ay doğdu, gördün mü? O rengi göklerden biz getirdik.",
                    "The Red Moon rose tonight, did you see? We brought that colour down from the heavens.",
                ),
                l(
                    Kind(K::RedDemon),
                    "Göksel Savaş'ta Lucifer'ın safındaydım. Gökler kan yağmuruyla sulandı, Michael'ın kılıcı bir türlü durmadı.",
                    "I fought on Lucifer's side in the War in Heaven. The skies were watered with rains of blood, and Michael's sword would not stop.",
                ),
                l(
                    Kind(K::RedDemon),
                    "Kaybettik, buraya sürüldük. Şimdi kavanoz alıyorum, sen dükkân işletiyorsun. İkimiz de birinin cezasıyız.",
                    "We lost and were driven down here. Now I buy jars and you run a shop. We are both somebody's sentence.",
                ),
            ];
            L
        }
        4 => {
            const L: &[Line] = &[
                l(
                    Kind(K::Hooded),
                    "Azazel'i tanır mısın? İnsanlara büyüyü o öğretti.",
                    "Do you know Azazel? He taught magic to humans.",
                ),
                l(
                    Kind(K::Hooded),
                    "Büyü yaratılışı bozar. Janlon'un dokusunu söküp başka biçime örer. Benim kürelerim de öyle örülür.",
                    "Magic corrupts creation. It unpicks the weave of Janlon and knits it into something else. That is how my orbs are knitted, too.",
                ),
                l(
                    Kind(K::Hooded),
                    "Kusurlarına bakmayı sürdür, satıcı. Herkes senin kadar dikkatli değil.",
                    "Keep checking for flaws, shopkeeper. Not everyone is as careful as you.",
                ),
            ];
            L
        }
        5 => {
            const L: &[Line] = &[
                l(
                    Kind(K::Glutton),
                    "Baal'in elçisiyim. Bereket satarım, karşılığında küçük şeyler isterim.",
                    "I am Baal's envoy. I sell abundance, and in return I ask for small things.",
                ),
                l(
                    Kind(K::Glutton),
                    "Kota her gün büyüyor, değil mi? Bana bir şey ver, kotan kendiliğinden dolsun.",
                    "Your quota grows every day, doesn't it? Give me something and it will fill itself.",
                ),
                l(You, "Ne istiyorsun?", "What do you want?"),
                l(
                    Kind(K::Glutton),
                    "Henüz bir şey değil. Ama o gün gelecek. Baal hep alır, satıcı. Hep en temizini.",
                    "Nothing, yet. But the day will come. Baal always takes, shopkeeper. Always the purest thing.",
                ),
                l(
                    You,
                    "Bazı pazarlıklar yapılmaz.",
                    "Some deals are not made.",
                ),
            ];
            L
        }
        6 => {
            const L: &[Line] = &[
                l(Stranger, "Korkma.", "Fear not."),
                l(
                    You,
                    "Bastığı yerde, kükürdün arasından bir çiçek açtı.",
                    "Where he stepped, a flower opened in the sulphur.",
                ),
                l(
                    Stranger,
                    "Bir şey almaya gelmedim. Bakmaya geldim. Lucifer size hayvan der; ben her bakışımda bir bahçe görürüm.",
                    "I did not come to buy. I came to look. Lucifer calls you animals; every time I look, I see a garden.",
                ),
                l(
                    Stranger,
                    "Janlonala'da bile Janlon'dan bir damla vardır. Satarken bile insan kalabilirsin. Kimseyi kandırma, kimseye kanma.",
                    "Even in Janlonala there is a drop of Janlon. You can stay human even while you sell. Cheat no one; let no one cheat you.",
                ),
                l(
                    You,
                    "Gitti. Tezgâhta ne ruh bıraktı ne iz. Yalnız bir çiçek.",
                    "He is gone. No soul left on the counter, no trace. Only a flower.",
                ),
            ];
            L
        }
        7 => {
            const L: &[Line] = &[
                l(
                    Kind(K::Skeleton),
                    "Tufan'dan önce de buradaydım. Gözcülerden birinin uşağıydım.",
                    "I was here before the Flood. I served one of the Watchers.",
                ),
                l(
                    Kind(K::Skeleton),
                    "Semyaza'yı zincire vurduklarını gördüm. Sevdiği insanlar uğruna düştü. O gün aşk da günah sayıldı.",
                    "I saw them chain Semyaza. He fell for the humans he loved. That day, love was counted as a sin too.",
                ),
                l(
                    Kind(K::Skeleton),
                    "Sana bir sır: bu tezgâhta ebediyen kalan olmadı. Ya kazana düşerler ya da bir gün bir yabancı gelir.",
                    "A secret: no one has stayed at this counter forever. Either they fall into the cauldron, or one day a stranger comes.",
                ),
                l(
                    You,
                    "Yabancı. Korkma demişti.",
                    "The stranger. He said: fear not.",
                ),
            ];
            L
        }
        8 => {
            const L: &[Line] = &[
                l(
                    Kind(K::Accountant),
                    "Dosyanda yeni bir not var. Bir haftadır tezgâhtasın ve hâlâ kazanda değilsin.",
                    "There is a new note in your file. A week at the counter and still not in the cauldron.",
                ),
                l(
                    Kind(K::Accountant),
                    "Yukarıdan biri seni sordu. Adını vermedi. Bastığı yerde çiçek açanlardan.",
                    "Someone from above asked about you. Gave no name. One of those who make flowers bloom where they step.",
                ),
                l(
                    Kind(K::Accountant),
                    "Janlonala'da duyulmuş şey değil. İşine bak, satıcı. Şimdilik.",
                    "Unheard of in Janlonala. Mind your counter, shopkeeper. For now.",
                ),
            ];
            L
        }
        _ => &[],
    }
}

/// Müşterinin teşekkür yerine ağzından kaçırdığı dedikodu; hikâyede o güne
/// gelinmişse açılır.
fn gossip(kind: CustomerKind) -> &'static [(u32, &'static str, &'static str)] {
    match kind {
        K::RedDemon => &[(
            3,
            "Kızıl Ay'ı gördüğünde beni hatırla. O kan bizim kanımızdı.",
            "When you see the Red Moon, remember me. That blood was ours.",
        )],
        K::EyeBeast => &[(
            3,
            "*Bütün gözleriyle aynı anda yukarıyı gösteriyor. Gökleri hâlâ özlüyor gibi.*",
            "*It points upward with every eye at once. It still seems to miss the heavens.*",
        )],
        K::Hooded => &[(
            4,
            "Azazel her şeyin taklidini yapabilirdi. Ruhun bile.",
            "Azazel could forge anything. Even a soul.",
        )],
        K::Imp => &[(
            2,
            "Mammon'a söyleme ama çaldıklarımı yine ona satıyorum. Hihi.",
            "Don't tell Mammon, but I sell what I steal right back to him. Heehee.",
        )],
        K::Accountant => &[
            (
                1,
                "Bilgin olsun: Michael'ın selamı 'Korkma'dır. Burada kimse kullanmaz.",
                "For your records: Michael's greeting is 'Fear not'. Nobody uses it down here.",
            ),
            (
                2,
                "Lucifer'a göre siz yıldızlara uzanan topraksınız. Ben size yalnız fatura keserim.",
                "To Lucifer you are dust reaching for the stars. I merely invoice you.",
            ),
        ],
        K::Skeleton => &[(
            7,
            "Tufan'ı hatırlıyorum. Su öyle yükseldi ki gökyüzü ıslandı.",
            "I remember the Flood. The water rose so high the sky got wet.",
        )],
        K::Glutton => &[(
            5,
            "Baal bana bir bahçe vaat etti. Ben de bahçeyi yedim.",
            "Baal promised me a garden. So I ate the garden.",
        )],
    }
}

/// Teşekkür yerine dedikodu söylensin mi; söylenecekse hangisi.
pub fn rumor(lang: Lang, kind: CustomerKind, day: u32, roll: usize) -> Option<String> {
    if roll % 10 >= 3 {
        return None;
    }
    let open: Vec<_> = gossip(kind).iter().filter(|(d, _, _)| *d <= day).collect();
    let (_, tr, en) = open.get(roll / 10 % open.len().max(1))?;
    Some(quoted(match lang {
        Lang::Tr => tr,
        Lang::En => en,
    }))
}

/// Konuşma tırnak içinde, davranış (`*...*`) tırnaksız: lang.rs replikleriyle aynı.
fn quoted(line: &str) -> String {
    if line.starts_with('*') {
        line.to_string()
    } else {
        format!("\"{line}\"")
    }
}

/// Gün başı konuşmasının sırası. Bir satır ekranda; Boşluk/Enter sonrakine geçer.
#[derive(Resource, Default)]
pub struct Story {
    /// Konuşması verilmiş son gün.
    pub told: u32,
    queue: VecDeque<(Who, &'static str, &'static str)>,
    /// Çekimde ve testte gün başı konuşması yok.
    pub disabled: bool,
    /// Son satırda seçim bekleniyor: [1] git, [2] kal.
    pub choice: bool,
}

impl Story {
    pub fn telling(&self) -> bool {
        !self.queue.is_empty()
    }

    pub fn new(enabled: bool) -> Self {
        Story {
            disabled: !enabled,
            ..default()
        }
    }

    pub fn reset(&mut self) {
        self.told = 0;
        self.queue.clear();
        self.choice = false;
    }
}

pub fn tell(
    keys: Res<ButtonInput<KeyCode>>,
    lang: Res<Lang>,
    mut shop: ResMut<ShopRes>,
    mut screen: ResMut<crate::menu::Screen>,
    day_over: Res<DayOver>,
    mut story: ResMut<Story>,
    mut speech: ResMut<Speech>,
    mut sfx: ResMut<Sfx>,
) {
    if story.disabled || day_over.0.is_some() {
        return;
    }
    let day = shop.0.day;
    if story.told != day {
        story.told = day;
        let (lines, choice) = morning(&shop.0);
        if crate::rules::stranger_day(day) {
            // Yabancı baktı: defter yeni dönem için açılır
            shop.0.reset_deeds();
        }
        story.choice = choice;
        story.queue = lines.iter().map(|l| (l.who, l.tr, l.en)).collect();
        if shop.0.blood_moon {
            story.queue.push_back((You, BLOOD_MOON.0, BLOOD_MOON.1));
        }
        if story.telling() {
            sfx.play(Cue::DayEnd, 0.35, 1.4);
        }
    } else if story.choice && story.queue.len() == 1 {
        // son satır seçim: yalnız 1 ya da 2
        if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::Numpad1) {
            story.choice = false;
            story.queue.clear();
            speech.line.clear();
            speech.who.clear();
            *screen = crate::menu::Screen::Epilogue(0);
            sfx.play(Cue::DayEnd, 0.6, 0.6);
            return;
        }
        if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::Numpad2) {
            story.choice = false;
            story.queue.clear();
            story.queue.extend(STRANGER_STAY.iter().map(|l| (l.who, l.tr, l.en)));
        }
    } else if story.telling()
        && (keys.just_pressed(KeyCode::Space)
            || keys.just_pressed(KeyCode::Enter)
            || keys.just_pressed(KeyCode::NumpadEnter))
    {
        story.queue.pop_front();
        if !story.telling() {
            speech.line.clear();
            speech.who.clear();
            return;
        }
    }
    if let Some((who, tr, en)) = story.queue.front() {
        let raw = match *lang {
            Lang::Tr => *tr,
            Lang::En => *en,
        };
        // iç ses tırnaksız, konuşanlar tırnaklı
        let mut line = if *who == You {
            raw.to_string()
        } else {
            quoted(raw)
        };
        if story.choice && story.queue.len() == 1 {
            line += match *lang {
                Lang::Tr => "\n[1] Yabancıyla git    [2] Tezgâhta kal",
                Lang::En => "\n[1] Go with the Stranger    [2] Stay at the counter",
            };
        }
        if speech.line != line {
            speech.say(who.name(*lang), line, f32::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_day_beat_has_both_languages() {
        for day in 1..=10 {
            for line in beat(day) {
                assert!(!line.tr.is_empty() && !line.en.is_empty(), "gün {day}");
                assert!(
                    !line.tr.contains('—') && !line.en.contains('—'),
                    "uzun tire: gün {day}"
                );
            }
        }
        assert!(!beat(1).is_empty());
        for lines in [STRANGER_OFFER, STRANGER_STAY, STRANGER_FALLEN].into_iter().chain(VISITS.iter().copied()) {
            for line in lines {
                assert!(!line.tr.contains('—') && !line.en.contains('—'));
            }
        }
    }

    #[test]
    fn stranger_judges_on_day_nine() {
        let mut shop = crate::rules::Shop::new(1);
        shop.day = crate::rules::STORY_DAYS + 1;
        let (lines, choice) = morning(&shop);
        assert!(choice && lines.len() == STRANGER_OFFER.len());
        shop.markups_sold = crate::rules::HONEST_MARKUPS + 1;
        let (lines, choice) = morning(&shop);
        assert!(!choice && lines.len() == STRANGER_FALLEN.len());
        // sonraki sabahlar ziyaretçi; 8 gün sonra Yabancı yine
        shop.day += 1;
        assert!(!morning(&shop).1 && morning(&shop).0.len() <= 3);
        shop.day = 2 * crate::rules::STORY_DAYS + 1;
        shop.reset_deeds();
        assert!(morning(&shop).1);
    }

    #[test]
    fn rumors_unlock_with_days() {
        // ilk gün yalnız muhasebecinin dedikodusu açık
        assert!((0..100).all(|r| rumor(Lang::Tr, K::Skeleton, 1, r).is_none()));
        assert!((0..100).any(|r| rumor(Lang::Tr, K::Skeleton, 7, r).is_some()));
        assert!((0..100).any(|r| rumor(Lang::En, K::Accountant, 1, r).is_some()));
    }
}
