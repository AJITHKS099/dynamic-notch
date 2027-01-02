//! Which festival falls on which day, country by country.
//!
//! Dates that follow the moon come from the calendars built into Windows, so they do not run out.

use crate::state::*;
use std::sync::Arc;
use windows::core::HSTRING;
use windows::Foundation::DateTime;
use windows::Globalization::{Calendar, CalendarIdentifiers, ClockIdentifiers};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene {
    Snow,
    Fireworks,
    Kites,
    Colours,
    Hearts,
    Holi,
    Diwali,
    Lanterns,
    Crescent,
    Eggs,
    Pumpkins,
    Blossom,
    Water,
    Confetti,
    Banners,
    Leaves,
    Clover,
    Candles,
    // From here on they belong to no day.
    Race,
    Tire,
    Rocket,
    Train,
    Plane,
    Ball,
    Fish,
    Campfire,
    Heartbeat,
    Duel,
    Dragon,
    // Kerala's own.
    Onam,
    Vishu,
    // Great rivalries.
    Curses,
    Football,
    Racers,
    Ninjas,
    Sabers,
    Tennis,
    Boxing,
    // Films for every day, drawn by the graphics chip.
    Aurora,
    BlackHole,
    Jellyfish,
    Koi,
    Clockwork,
    Origami,
    Whale,
    Window,
    Seasons,
    Balloons,
    Planets,
    Lighthouse,
    Butterfly,
    Hokusai,
}
use Scene::*;
/// The order is stored in people's settings: add new ones at the end.
pub const SCENES: [Scene; 52] = [Snow, Fireworks, Kites, Colours, Hearts, Holi, Diwali, Lanterns, Crescent, Eggs, Pumpkins, Blossom, Water, Confetti, Banners, Leaves, Clover, Candles, Race, Tire, Rocket, Train, Plane, Ball, Fish, Campfire, Heartbeat, Duel, Dragon, Onam, Vishu, Curses, Football, Racers, Ninjas, Sabers, Tennis, Boxing, Aurora, BlackHole, Jellyfish, Koi, Clockwork, Origami, Whale, Window, Seasons, Balloons, Planets, Lighthouse, Butterfly, Hokusai];
pub const SCENE_NAMES: [&str; 52] = ["Snow", "Fireworks", "Kites", "National colours", "Hearts", "Holi", "Diwali", "Lanterns", "Crescent moon", "Easter eggs", "Pumpkins", "Blossom", "Water", "Confetti", "Paper banners", "Autumn leaves", "Clover", "Hanukkah", "Race car", "Spinning tire", "Rocket", "Train", "Paper plane", "Basketball", "Fish", "Campfire", "Heartbeat", "Goku vs Saitama", "Dragon", "Onam", "Vishu", "Sukuna vs Gojo", "Ronaldo vs Messi", "Senna vs Prost", "Naruto vs Sasuke", "Luke vs Vader", "Federer vs Nadal", "Ali vs Frazier", "Northern lights", "Black hole", "Jellyfish", "Koi pond", "Clockwork", "Origami", "Sky whale", "Cat at the window", "Four seasons", "Hot-air balloons", "Planets", "Lighthouse", "Butterfly", "Hokusai"];

/// Code, name, national days (month and day), colours and customs.
/// Colours: R red, W white, B blue, G green, Y yellow, O orange, K black, L light blue, M maroon. "/" sets them side by side.
/// Customs: a carnival, b midsummer, c Lunar New Year, d Diwali, e Eid, f Bonfire Night, g/G Thanksgiving (US/Canada), h Holi,
/// i St Patrick, j Hanukkah, k kites, l Day of the Dead, m Mid-Autumn, n Nowruz, o Orthodox Easter, q Ethiopian New Year,
/// s cherry blossom, t water festival, w Halloween, z Christmas on 7 January.
/// Not kept there: u Easter, v Valentine's Day, x 25 December and Easter, y 1 January.
const COUNTRIES: &str = "\
AF|Afghanistan|0819|/KRG|enxvy
AL|Albania|1128|RKR|e
DZ|Algeria|0705,1101|GWR|ex
AD|Andorra|0908|/BYR|
AO|Angola|1111|RYK|a
AG|Antigua and Barbuda|1101|KBWR|
AR|Argentina|0525,0709|LWL|a
AM|Armenia|0921|RBO|zx
AU|Australia|0126|GYG|w
AT|Austria|1026|RWR|
AZ|Azerbaijan|0528|LRG|enxu
BS|Bahamas|0710|LYL|
BH|Bahrain|1216|/WR|eu
BD|Bangladesh|0326,1216|GRG|eu
BB|Barbados|1130|/BYB|
BY|Belarus|0703|RGR|zo
BE|Belgium|0721|/KYR|a
BZ|Belize|0921|RBWBR|
BJ|Benin|0801|GYR|
BT|Bhutan|1217|YO|x
BO|Bolivia|0806|RYG|a
BA|Bosnia and Herzegovina||BYB|e
BW|Botswana|0930|LWKWL|
BR|Brazil|0907|GYB|a
BN|Brunei|0223|YWK|ecxv
BG|Bulgaria|0303|WGR|o
BF|Burkina Faso|1211|RYG|e
BI|Burundi|0701|RWG|
CV|Cabo Verde|0705|BWRWB|a
KH|Cambodia|1109|BRB|tx
CM|Cameroon|0520|/GRY|
CA|Canada|0701|/RWR|wG
CF|Central African Republic|1201|BWGY|
TD|Chad|0811|/BYR|e
CL|Chile|0918|BWR|
CN|China|1001|RYR|cmx
CO|Colombia|0720|YBR|a
KM|Comoros|0706|YWRB|ex
CG|Congo|0815|GYR|
CD|Congo (DR)|0630|LYRYL|
CR|Costa Rica|0915|BWRWB|
CI|Côte d'Ivoire|0807|/OWG|e
HR|Croatia|0530|RWB|a
CU|Cuba|1010|BWBWR|
CY|Cyprus|1001|WOW|oa
CZ|Czechia|1028|WBR|
DK|Denmark|0605|RWR|b
DJ|Djibouti|0627|LWG|ex
DM|Dominica|1103|GYKWR|a
DO|Dominican Republic|0227|BWR|a
EC|Ecuador|0810|YBR|a
EG|Egypt|0723,1006|RWK|ezx
SV|El Salvador|0915|BWB|
GQ|Equatorial Guinea|1012|GWR|
ER|Eritrea|0524|GRL|ezo
EE|Estonia|0224|LKW|b
SZ|Eswatini|0906|LYRYL|
ET|Ethiopia|0302|GYR|ezoqxy
FJ|Fiji|1010|LWR|d
FI|Finland|1206|WBW|b
FR|France|0714|/BWR|
GA|Gabon|0817|GYB|
GM|Gambia|0218|RBG|e
GE|Georgia|0526|WRW|zox
DE|Germany|1003|KRY|a
GH|Ghana|0306|RYG|e
GR|Greece|0325,1028|BWBWB|oa
GD|Grenada|0207|RYG|a
GT|Guatemala|0915|/LWL|l
GN|Guinea|1002|/RYG|e
GW|Guinea-Bissau|0924|RYG|ea
GY|Guyana|0526|GYR|dhe
HT|Haiti|0518|BR|a
HN|Honduras|0915|BWB|
HK|Hong Kong||RWR|cm
HU|Hungary|0315,0820,1023|RWG|
IS|Iceland|0617|BWRWB|
IN|India|0126,0815|OWG|dhke
ID|Indonesia|0817|RW|ec
IR|Iran|0211|GWR|enxvy
IQ|Iraq|1003|RWK|enx
IE|Ireland||/GWO|iw
IL|Israel||WBWBW|jx
IT|Italy|0602|/GWR|a
JM|Jamaica|0806|GYK|
JP|Japan|0211|WRW|suw
JO|Jordan|0525|KWG|eu
KZ|Kazakhstan|1025,1216|LYL|nezxu
KE|Kenya|0601,1212|KWRWG|e
KI|Kiribati|0712|RYB|
XK|Kosovo|0217|BYB|e
KW|Kuwait|0225|GWR|exv
KG|Kyrgyzstan|0831|RYR|nezx
LA|Laos|1202|RBR|tx
LV|Latvia|1118|MWM|b
LB|Lebanon|1122|RWR|e
LS|Lesotho|1004|BWG|
LR|Liberia|0726|RWRWR|
LY|Libya|1224|RKG|exv
LI|Liechtenstein|0815|BR|
LT|Lithuania|0216,0311|YGR|b
LU|Luxembourg|0623|RWL|
MG|Madagascar|0626|WRG|
MW|Malawi|0706|KRG|e
MY|Malaysia|0831,0916|RWBY|ecmdu
MV|Maldives|0726|RGR|exv
ML|Mali|0922|/GYR|ex
MT|Malta|0921|/WR|a
MH|Marshall Islands|0501|BOWB|
MR|Mauritania|1128|RGYGR|exv
MU|Mauritius|0312|RBYG|dceh
MX|Mexico|0916|/GWR|la
FM|Micronesia|1103|LWL|
MD|Moldova|0827|/BYR|zo
MC|Monaco|1119|RW|
MN|Mongolia|0711|/RBR|x
ME|Montenegro|0713|YRY|zoe
MA|Morocco|0730,1118|RGR|ex
MZ|Mozambique|0625|GWKWY|e
MM|Myanmar|0104|YGR|tx
NA|Namibia|0321|BWRWG|
NR|Nauru|0131|BYB|
NP|Nepal|0920|BRB|dhxy
NL|Netherlands|0427|RWB|
NZ|New Zealand|0206|BWRWB|w
NI|Nicaragua|0915|BWB|
NE|Niger|1218|OWG|e
NG|Nigeria|1001|/GWG|e
KP|North Korea|0909|BWRWB|cx
MK|North Macedonia|0908|YRY|zoex
NO|Norway|0517|RWBWR|b
OM|Oman|1120|WRG|ex
PK|Pakistan|0323,0814|/WG|exv
PW|Palau|0709|LYL|
PS|Palestine|1115|KWG|e
PA|Panama|1103|BWR|a
PG|Papua New Guinea|0916|RYK|
PY|Paraguay|0515|RWB|
PE|Peru|0728|/RWR|
PH|Philippines|0612|BWR|ecwu
PL|Poland|0503,1111|WR|
PT|Portugal|0610|/GR|a
QA|Qatar|1218|/WM|ex
RO|Romania|1201|/BYR|o
RU|Russia|0612|WBR|zox
RW|Rwanda|0701|LYG|
KN|Saint Kitts and Nevis|0919|GYKYR|
LC|Saint Lucia|0222|LWKY|
VC|Saint Vincent|1027|/BYG|
WS|Samoa|0601|RBR|
SM|San Marino|0903|WL|
ST|São Tomé and Príncipe|0712|GYG|
SA|Saudi Arabia|0222,0923|GWG|exv
SN|Senegal|0404|/GYR|e
RS|Serbia|0215|RBW|zox
SC|Seychelles|0629|BYRWG|
SL|Sierra Leone|0427|GWL|e
SG|Singapore|0809|RW|cmdeu
SK|Slovakia|0901|WBR|
SI|Slovenia|0625|WBR|a
SB|Solomon Islands|0707|BYG|
SO|Somalia|0701|LWL|exv
ZA|South Africa|0427|RWGYK|
KR|South Korea|0815,1003|WRBW|cmsu
SS|South Sudan|0709|KWRWG|
ES|Spain|1012|RYR|a
LK|Sri Lanka|0204|GOM|de
SD|Sudan||RWK|ezx
SR|Suriname|1125|GWRWG|dhe
SE|Sweden|0606|BYB|b
CH|Switzerland|0801|RWR|a
SY|Syria|0417|GWK|e
TW|Taiwan|1010|RBWR|cmx
TJ|Tajikistan|0909|RWG|nex
TZ|Tanzania|1209|GYKYL|e
TH|Thailand|1205|RWBWR|tx
TL|Timor-Leste|0520,1128|RYK|
TG|Togo|0427|GYGYG|
TO|Tonga|1104|RWR|
TT|Trinidad and Tobago|0831|RWKWR|dhea
TN|Tunisia|0320|RWR|ex
TR|Türkiye|0423,1029|RWR|ex
TM|Turkmenistan|0927|GRG|nex
TV|Tuvalu|1001|LYL|
UG|Uganda|1009|KYR|e
UA|Ukraine|0824|BY|o
AE|United Arab Emirates|1202|GWK|eu
GB|United Kingdom||BWRWB|wf
US|United States|0704|RWB|wg
UY|Uruguay|0825|WBWBW|a
UZ|Uzbekistan|0901|LWG|nex
VU|Vanuatu|0730|RKG|
VE|Venezuela|0705|YBR|a
VN|Vietnam|0902|RYR|cmu
YE|Yemen|0522|RWK|exv
ZM|Zambia|1024|GRKO|
ZW|Zimbabwe|0418|GYRKR|";

#[derive(Clone, Copy)]
pub struct Country {
    pub code: &'static str,
    pub name: &'static str,
    days: &'static str,
    pub colours: &'static str,
    ways: &'static str,
}
pub fn countries() -> impl Iterator<Item = Country> {
    COUNTRIES.lines().filter_map(|l| {
        let mut p = l.split('|');
        Some(Country { code: p.next()?, name: p.next()?, days: p.next()?, colours: p.next()?, ways: p.next()? })
    })
}
fn find(code: &str) -> Option<Country> {
    countries().find(|c| c.code == code)
}
pub fn name(code: &str) -> &str {
    find(code).map_or(code, |c| c.name)
}
/// The region set in Windows.
fn region() -> String {
    use windows::Win32::Globalization::*;
    static ONCE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let ask = || unsafe {
        let mut b = [0u16; 8];
        let n = GetGeoInfoW(GetUserGeoID(GEOCLASS_NATION), GEO_ISO2, Some(&mut b), 0);
        String::from_utf16_lossy(&b[..(n - 1).clamp(0, 7) as usize])
    };
    ONCE.get_or_init(ask).clone()
}
/// The country that counts: the one picked, else the weather city's, else Windows' region.
pub fn country(c: &crate::store::Config) -> String {
    match (c.country.is_empty(), c.near.is_empty()) {
        (false, _) => c.country.clone(),
        (_, false) => c.near.clone(),
        _ => region(),
    }
}

type Date = (i32, i32, i32);
/// Days since a fixed point, for comparing dates across months. A Tuesday has remainder 0.
pub fn day((y, m, d): Date) -> i32 {
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + d
}
fn date(n: i32) -> Date {
    // Close from below, then step.
    let mut y = (n as f64 / 365.2425) as i32;
    while day((y + 1, 1, 1)) <= n {
        y += 1;
    }
    while day((y, 1, 1)) > n {
        y -= 1;
    }
    let m = (1..=12).rev().find(|m| day((y, *m, 1)) <= n).unwrap_or(1);
    (y, m, n - day((y, m, 1)) + 1)
}
pub fn today() -> Date {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (t.wYear as i32, t.wMonth as i32, t.wDay as i32)
}
fn easter(y: i32) -> i32 {
    let (a, b, c) = (y % 19, y / 100, y % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let n = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
    day((y, n / 31, n % 31 + 1))
}
fn orthodox_easter(y: i32) -> i32 {
    let d = (19 * (y % 19) + 15) % 30;
    let n = d + (2 * (y % 4) + 4 * (y % 7) - d + 34) % 7 + 114;
    // The two calendars drift apart by a day in most centuries.
    day((y, n / 31, n % 31 + 1)) + y / 100 - y / 400 - 2
}

// These two follow Indian reckoning, which Windows does not know. Extend the lists after 2031.
const HOLI: [Date; 5] = [(2027, 3, 22), (2028, 3, 11), (2029, 3, 1), (2030, 3, 20), (2031, 3, 9)];
const DIWALI: [Date; 5] = [(2027, 10, 29), (2028, 10, 17), (2029, 11, 5), (2030, 10, 26), (2031, 11, 14)];
/// Thiruvonam: the moon in Shravana while the sun is in Leo. Worked out from their positions; the same sum gives every known date from 2015 to 2027.
const ONAM: [Date; 9] = [(2027, 9, 12), (2028, 9, 1), (2029, 8, 22), (2030, 9, 9), (2031, 8, 30), (2032, 9, 16), (2033, 9, 7), (2034, 8, 28), (2035, 9, 14)];

/// Windows' other calendars. Each is missing where Windows lacks it.
struct Moons {
    islamic: Option<Calendar>,
    chinese: Option<Calendar>,
    hebrew: Option<Calendar>,
}
impl Moons {
    fn load() -> Moons {
        let get = |id: windows::core::Result<HSTRING>| {
            let langs = windows_collections::IIterable::<HSTRING>::from(vec![HSTRING::from("en-US")]);
            Calendar::CreateCalendarWithTimeZone(&langs, &id.ok()?, &ClockIdentifiers::TwentyFourHour().ok()?, &HSTRING::from("Etc/UTC")).ok()
        };
        Moons { islamic: get(CalendarIdentifiers::UmAlQura()), chinese: get(CalendarIdentifiers::ChineseLunar()), hebrew: get(CalendarIdentifiers::Hebrew()) }
    }
    /// Month and day there, at noon.
    fn on(c: &Option<Calendar>, n: i32) -> (i32, i32) {
        let at = || {
            let c = c.as_ref()?;
            c.SetDateTime(DateTime { UniversalTime: ((n - day((1601, 1, 1))) as i64 * 24 + 12) * 36_000_000_000 }).ok()?;
            Some((c.Month().ok()?, c.Day().ok()?))
        };
        at().unwrap_or((0, 0))
    }
}

pub type Fest = (&'static str, Scene);

/// The festival on a day. Those of the country itself go before those kept everywhere.
fn on_day(n: i32, code: &str, moons: &Moons) -> Option<Fest> {
    let (y, m, d) = date(n);
    let c = find(code).unwrap_or(Country { code: "", name: "", days: "", colours: "", ways: "" });
    let has = |w: char| c.ways.contains(w);
    let near = |list: &[Date], before: i32, after: i32| list.iter().any(|f| (-before..=after).contains(&(n - day(*f))));
    // The nth weekday of a month; `week` counts from Tuesday.
    let nth = |m: i32, week: i32, nth: i32| {
        let first = day((y, m, 1));
        first + (week - first).rem_euclid(7) + 7 * (nth - 1)
    };
    // National days, from the evening before.
    for md in c.days.split(',').filter_map(|s| s.parse::<i32>().ok()) {
        if (0..=1).contains(&(day((y, md / 100, md % 100)) - n)) {
            let name = match (code, md) {
                ("IN", 126) => "Republic Day",
                ("IN" | "PK" | "ID" | "US" | "BR" | "MX" | "UA", _) if md != 323 => "Independence Day",
                ("CA", _) => "Canada Day",
                ("AU", _) => "Australia Day",
                ("FR", _) => "Bastille Day",
                ("NL", _) => "King's Day",
                ("DE", _) => "German Unity Day",
                ("TR", 1029) => "Republic Day",
                _ => "National Day",
            };
            return Some((name, Colours));
        }
    }
    if has('e') {
        match Moons::on(&moons.islamic, n) {
            (9, 1..=2) => return Some(("Ramadan", Crescent)),
            (10, 1..=3) => return Some(("Eid al-Fitr", Crescent)),
            (12, 10..=12) => return Some(("Eid al-Adha", Crescent)),
            _ => {}
        }
    }
    if has('c') {
        let on = |n| Moons::on(&moons.chinese, n);
        if on(n + 1) == (1, 1) || matches!(on(n), (1, 1..=4)) {
            return Some(("Lunar New Year", Lanterns));
        }
        // Only one full moon falls in this window, whatever the leap months do.
        if has('m') && (907..=1009).contains(&(m * 100 + d)) && (14..=16).contains(&on(n).1) {
            return Some(("Mid-Autumn Festival", Lanterns));
        }
    }
    // 25 Kislev and the seven days after it.
    if has('j') && (0..8).any(|k| Moons::on(&moons.hebrew, n - k) == (3, 25)) {
        return Some(("Hanukkah", Candles));
    }
    if has('h') && near(&HOLI, 1, 1) {
        return Some(("Holi", Holi));
    }
    if code == "IN" && near(&ONAM, 1, 2) {
        return Some(("Onam", Onam));
    }
    // The sun enters Aries late on the 14th in two of every four years, and the feast is then on the 15th.
    let vishu = day((y, 4, if y % 4 < 2 { 14 } else { 15 }));
    if code == "IN" && (vishu - 1..=vishu).contains(&n) {
        return Some(("Vishu", Vishu));
    }
    if has('d') && near(&DIWALI, 2, 1) {
        return Some(("Diwali", Diwali));
    }
    let west = easter(y);
    let spring = if has('o') { orthodox_easter(y) } else { west };
    // Orthodox carnival ends with the Monday 48 days before Easter.
    let lent = if has('o') { spring - 48 } else { west - 47 };
    let md = m * 100 + d;
    let fixed = [
        ('k', md, 113, 115, "Makar Sankranti", Kites),
        ('z', md, 106, 107, "Christmas", Snow),
        ('i', md, 316, 317, "St Patrick's Day", Clover),
        ('n', md, 320, 322, "Nowruz", Blossom),
        ('s', md, 325, 405, "Cherry blossom", Blossom),
        ('t', md, 413, 415, "Water Festival", Water),
        ('q', md, 911, 912, "Enkutatash", Blossom),
        ('w', md, 1030, 1031, "Halloween", Pumpkins),
        ('l', md, 1101, 1102, "Day of the Dead", Banners),
        ('f', md, 1105, 1105, "Bonfire Night", Fireworks),
        ('a', n, lent - 3, lent, "Carnival", Confetti),
        ('g', n, nth(11, 2, 4) - 1, nth(11, 2, 4), "Thanksgiving", Leaves),
        ('G', n, nth(10, 6, 2) - 1, nth(10, 6, 2), "Thanksgiving", Leaves),
    ];
    if let Some(f) = fixed.iter().find(|f| has(f.0) && (f.2..=f.3).contains(&f.1)) {
        return Some((f.4, f.5));
    }
    // Midsummer's Eve is the Friday from 19 to 25 June.
    let eve = day((y, 6, 19)) + (3 - day((y, 6, 19))).rem_euclid(7);
    if has('b') && (0..=1).contains(&(n - eve)) {
        return Some(("Midsummer", Blossom));
    }
    match md {
        1230..=1231 | 101..=102 if !has('y') => Some(("New Year", Fireworks)),
        1215..=1229 if !has('x') => Some(("Christmas", Snow)),
        213..=214 if !has('v') => Some(("Valentine's Day", Hearts)),
        _ if !has('x') && !has('u') && (-1..=1).contains(&(n - spring)) => Some(("Easter", Eggs)),
        _ => None,
    }
}

/// What the notch needs to know for one day in one country.
#[derive(Clone, Default)]
pub struct Festive {
    pub now: Option<Fest>,
    /// "Republic Day, 25 Jan"
    pub next: String,
    pub colours: &'static str,
}
fn work_out(country: String, n: i32) -> Festive {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let moons = Moons::load();
    let now = on_day(n, &country, &moons);
    let next = (n + 1..n + 380).filter_map(|k| Some((k, on_day(k, &country, &moons)?.0))).find(|(_, f)| now.is_none_or(|w| w.0 != *f));
    let next = next.map_or(String::new(), |(k, f)| {
        let (_, m, d) = date(k);
        format!("{f}, {d} {}", MONTHS[m as usize - 1])
    });
    Festive { now, next, colours: find(&country).map_or("", |c| c.colours) }
}
/// Works it out in the background: the calendars take a moment to load.
pub fn ask(hub: &Arc<Hub>, country: String, n: i32) {
    let hub = hub.clone();
    std::thread::spawn(move || {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let f = work_out(country, n);
        hub.lock().fest = f;
        hub.wake();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(code: &str, d: Date) -> Option<&'static str> {
        on_day(day(d), code, &Moons::load()).map(|f| f.0)
    }

    #[test]
    fn dates_go_both_ways() {
        for d in [(2024, 2, 29), (2026, 12, 31), (2027, 1, 1), (2028, 3, 1), (2100, 2, 28)] {
            assert_eq!(date(day(d)), d);
        }
        assert_eq!(day((2026, 12, 23)).rem_euclid(7), 1, "a Wednesday");
    }

    #[test]
    fn easter_moves() {
        for (y, m, d) in [(2025, 4, 20), (2026, 4, 5), (2027, 3, 28), (2028, 4, 16)] {
            assert_eq!(date(easter(y)), (y, m, d));
        }
        for (y, m, d) in [(2024, 5, 5), (2025, 4, 20), (2026, 4, 12), (2027, 5, 2)] {
            assert_eq!(date(orthodox_easter(y)), (y, m, d));
        }
    }

    #[test]
    fn moon_festivals_match_known_dates() {
        for (c, d, f) in [
            ("CN", (2025, 1, 29), "Lunar New Year"),
            ("VN", (2026, 2, 17), "Lunar New Year"),
            ("SG", (2027, 2, 6), "Lunar New Year"),
            ("CN", (2025, 10, 6), "Mid-Autumn Festival"),
            ("KR", (2026, 9, 25), "Mid-Autumn Festival"),
            ("HK", (2028, 10, 3), "Mid-Autumn Festival"),
            ("SA", (2025, 3, 30), "Eid al-Fitr"),
            ("ID", (2026, 3, 21), "Eid al-Fitr"),
            ("TR", (2025, 6, 6), "Eid al-Adha"),
            ("EG", (2026, 2, 18), "Ramadan"),
            ("IL", (2025, 12, 15), "Hanukkah"),
            ("IL", (2025, 12, 22), "Hanukkah"),
            ("IL", (2026, 12, 5), "Hanukkah"),
        ] {
            assert_eq!(on(c, d), Some(f), "{c} {d:?}");
        }
        assert_eq!(on("IL", (2025, 12, 23)), None);
        assert_eq!(on("CN", (2027, 2, 4)), None);
    }

    #[test]
    fn each_country_keeps_its_own() {
        for (c, d, f) in [
            ("IN", (2026, 12, 23), Some("Christmas")),
            ("IN", (2026, 12, 31), Some("New Year")),
            ("IN", (2027, 1, 14), Some("Makar Sankranti")),
            ("IN", (2027, 1, 26), Some("Republic Day")),
            ("IN", (2027, 1, 27), None),
            ("IN", (2027, 8, 15), Some("Independence Day")),
            ("IN", (2027, 10, 27), Some("Diwali")),
            ("IN", (2029, 2, 28), Some("Holi")),
            ("IN", (2027, 7, 4), None),
            ("IN", (2027, 9, 10), None),
            ("IN", (2027, 9, 11), Some("Onam")),
            ("IN", (2027, 9, 12), Some("Onam")),
            ("IN", (2027, 9, 15), None),
            ("IN", (2027, 4, 15), Some("Vishu")),
            ("IN", (2027, 4, 16), None),
            ("IN", (2029, 4, 14), Some("Vishu")),
            ("IN", (2029, 4, 15), None),
            ("LK", (2027, 4, 15), None),
            ("US", (2027, 7, 4), Some("Independence Day")),
            ("US", (2027, 1, 26), None),
            ("US", (2027, 11, 25), Some("Thanksgiving")),
            ("CA", (2027, 10, 11), Some("Thanksgiving")),
            ("US", (2027, 10, 31), Some("Halloween")),
            ("GB", (2027, 11, 5), Some("Bonfire Night")),
            ("IE", (2027, 3, 17), Some("St Patrick's Day")),
            ("MX", (2027, 11, 2), Some("Day of the Dead")),
            ("BR", (2027, 2, 9), Some("Carnival")),
            ("BR", (2027, 2, 10), None),
            ("TH", (2027, 4, 14), Some("Water Festival")),
            ("SE", (2027, 6, 25), Some("Midsummer")),
            ("SE", (2027, 6, 26), Some("Midsummer")),
            ("SE", (2027, 6, 24), None),
            ("CA", (2027, 10, 12), None),
            ("US", (2027, 11, 26), None),
            ("DE", (2027, 3, 28), Some("Easter")),
            ("GR", (2027, 3, 28), None),
            ("GR", (2027, 5, 2), Some("Easter")),
            ("RU", (2027, 1, 7), Some("Christmas")),
            ("SA", (2026, 12, 25), None),
            ("FR", (2027, 7, 14), Some("Bastille Day")),
            ("??", (2027, 1, 1), Some("New Year")),
        ] {
            assert_eq!(on(c, d), f, "{c} {d:?}");
        }
    }

    #[test]
    fn the_list_is_sound() {
        let all: Vec<_> = countries().collect();
        assert_eq!(all.len(), COUNTRIES.lines().count());
        assert!(all.len() > 190, "{}", all.len());
        for c in &all {
            assert!(c.code.len() == 2 && !c.name.is_empty());
            assert_eq!(all.iter().filter(|o| o.code == c.code).count(), 1, "{}", c.name);
            assert!(c.colours.trim_start_matches('/').len() >= 2 && c.colours.trim_start_matches('/').chars().all(|x| "RWBGYOKLM".contains(x)), "{}", c.name);
            assert!(c.ways.chars().all(|w| "abcdefgGhijklmnoqstuvwxyz".contains(w)), "{}", c.name);
            for d in c.days.split(',').filter(|d| !d.is_empty()) {
                let n: i32 = d.parse().unwrap();
                assert_eq!(date(day((2027, n / 100, n % 100))), (2027, n / 100, n % 100), "{}", c.name);
            }
            // Every country has something to look forward to.
            assert!(!work_out(c.code.into(), day((2027, 6, 1))).next.is_empty(), "{}", c.name);
        }
        assert_eq!(region().len(), 2);
        assert_eq!(work_out("IN".into(), day((2027, 1, 20))).next, "Republic Day, 25 Jan");
    }
}
