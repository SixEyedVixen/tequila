//! The weather's options (`[weather]` in `settings.ini`), for the engine's part of them ([`crate::engine`], `weather` and `sky`), which reads them in
//! every frame on the game's thread. From Tequila's classic version (`larp-hle` `settings.rs`); Dynamic Weather & Seasons is by kGierek (GPL-3.0-or-later).
use std::sync::atomic::{AtomicBool, AtomicI16, AtomicU8, AtomicU16, Ordering};
use std::sync::{Mutex, PoisonError};

use larp_game::settings::{SETTINGS, Target};

// The weather options of the F10 menu, read by `engine::weather` on the title's
// thread every frame. 0 (and, for the rain chance, `u8::MAX`): left at
// default, so the environment's value counts.
static WEATHER_SEASONS: AtomicU8 = AtomicU8::new(0);
static RAIN_CHANCE: AtomicU8 = AtomicU8::new(u8::MAX);
// Tenths (10 = x1); 0: default.
static RAIN_LENGTH: AtomicU8 = AtomicU8::new(0);
static HURRICANES: AtomicU8 = AtomicU8::new(0);
// Percent (100 = as the game); 0: default.
static DAY_LENGTH: AtomicU16 = AtomicU16::new(0);
static NIGHT_LENGTH: AtomicU16 = AtomicU16::new(0);
// The part of the weather in percent; `SHARE_LESS` (-1): about half of the game's own;
// `SHARE_DEFAULT`: as the game.
const SHARE_DEFAULT: i16 = -2;
const SHARE_LESS: i16 = -1;
static FOG: AtomicI16 = AtomicI16::new(SHARE_DEFAULT);
static CLOUDS: AtomicI16 = AtomicI16::new(SHARE_DEFAULT);
static STORMS: AtomicI16 = AtomicI16::new(SHARE_DEFAULT);
static RAIN: AtomicI16 = AtomicI16::new(SHARE_DEFAULT);
// 0 default (all seasons), 1 all seasons, 2 the rainy seasons only.
static RAIN_WHERE: AtomicU8 = AtomicU8::new(0);
// When a new season is drawn out of turn: 0 default (its days only), else 1 + the choice
// (0 restart, 1 every load, 2 its days only).
static NEW_SEASON_AFTER: AtomicU8 = AtomicU8::new(0);
// Florida overhaul: the dry seasons' rain in percent of the mod's own; `SHARE_DEFAULT`: 100.
static DRY_RAIN: AtomicI16 = AtomicI16::new(SHARE_DEFAULT);
// Falling snow: 0 off (default), 1 winter only, 2 every season.
static SNOW_WHEN: AtomicU8 = AtomicU8::new(0);
// How often in 100 a dry weather brings snow, and a rain is snow instead.
static SNOW_DRY: AtomicU8 = AtomicU8::new(SNOW_DRY_DEFAULT);
const SNOW_DRY_DEFAULT: u8 = 15;
static SNOW_RAIN: AtomicU8 = AtomicU8::new(0);
static WHITE_CHRISTMAS: AtomicBool = AtomicBool::new(false);
static SNOW_MISSIONS: AtomicBool = AtomicBool::new(false);
// Weathers from every season (default) or from their own only.
static EVERY_SEASON: AtomicBool = AtomicBool::new(true);
static MISSION_WEATHERS: AtomicBool = AtomicBool::new(false);
// After a sleep through the night, how long after the clock jumps the new season and
// weather show, in ms; 0: the default.
static SLEEP_DELAY_MS: AtomicU16 = AtomicU16::new(0);
/// The default of that, so the new weather lands on the dark moment as he wakes.
const SLEEP_DELAY_DEFAULT_MS: u16 = 3940;
// In-game days; 0: default.
static SEASON_DAYS: AtomicU8 = AtomicU8::new(0);
// Counts every change of the shuffle choice.
static SHUFFLES: AtomicU8 = AtomicU8::new(0);
static SHUFFLE_CHOICE: AtomicU8 = AtomicU8::new(0);
// The weather picker: the choice, 1 + the place in its list; 0 off.
static PICK: AtomicU8 = AtomicU8::new(0);
// The preview tool: its choice (0 off) and a count of its changes.
static PREVIEW_CHOICE: AtomicU8 = AtomicU8::new(0);
static PREVIEW_STEPS: AtomicU8 = AtomicU8::new(0);
// By rank, which of `SEASON_CHANCES`: 0 on (default), 1 off, 2 to 6 a share.
static SEASON_CHANCE: [AtomicU8; 8] = [const { AtomicU8::new(0) }; 8];
/// Shares a season can have, by the index in `SEASON_CHANCES` from 2.
const SEASON_SHARES: [u32; 5] = [10, 25, 50, 75, 100];

/// The F10 menu's season mode: 1 vanilla (the story's), 2 florida overhaul,
/// 3 random jumps; `None` when left at default.
pub(crate) fn weather_seasons() -> Option<u8> {
    let v = WEATHER_SEASONS.load(Ordering::Relaxed);
    (v != 0).then_some(v)
}

/// The F10 menu's rain chance, 0 to 1; `None` when left at default.
pub(crate) fn rain_chance() -> Option<f32> {
    let v = RAIN_CHANCE.load(Ordering::Relaxed);
    (v <= 100).then(|| f32::from(v) / 100.0)
}

/// How many times longer rain lasts (1 = as the game); 1 when left at default.
pub(crate) fn rain_length() -> f32 {
    match RAIN_LENGTH.load(Ordering::Relaxed) {
        0 => 1.0,
        v => f32::from(v) / 10.0,
    }
}

/// How the F10 menu wants hurricanes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hurricanes {
    Off,
    /// A few days of the wet season.
    Rare,
    /// This many days in 100, in any season.
    Chance(u32),
}

/// The F10 menu's hurricane choice; rare when left at default.
pub(crate) fn hurricanes() -> Hurricanes {
    // Stored as 1 + the choice (0 off, 1 rare, else a percent); left at default: rare.
    match HURRICANES.load(Ordering::Relaxed) {
        0 | 2 => Hurricanes::Rare,
        1 => Hurricanes::Off,
        v => Hurricanes::Chance(u32::from(v - 1).min(100)),
    }
}

/// How long the day and the night last against the title's clock (1 = as the
/// game), each 1 when left at default.
pub(crate) fn day_night_length() -> (f32, f32) {
    let get = |a: &AtomicU16| match a.load(Ordering::Relaxed) {
        0 => 1.0,
        v => f32::from(v) / 100.0,
    };
    (get(&DAY_LENGTH), get(&NIGHT_LENGTH))
}

/// What the F10 menu wants the weather types to be like; the default leaves
/// them to the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Types {
    /// Parts in 100 of the weather (`None`: the game's).
    pub storms: Option<u32>,
    pub rain: Option<u32>,
    pub fog: Option<u32>,
    pub clouds: Option<u32>,
    /// About half of the game's own.
    pub less_fog: bool,
    pub less_clouds: bool,
    /// `rain` is for the rainy seasons only.
    pub rain_wet_season: bool,
    /// The Florida overhaul is the season mode: every season can rain and storm,
    /// where the menu leaves rain or storms at the game's. Set by `engine::weather`, which knows the mode in force.
    pub florida: bool,
    /// Florida overhaul: the dry seasons' rain in percent of the mod's own (`None`: 100).
    pub dry_rain: Option<u32>,
}

/// The F10 menu's weather type choices.
pub(crate) fn weather_types() -> Types {
    let share = |a: &AtomicI16| u32::try_from(a.load(Ordering::Relaxed)).ok().map(|v| v.min(100));
    let less = |a: &AtomicI16| a.load(Ordering::Relaxed) == SHARE_LESS;
    let rain = share(&RAIN);
    Types {
        storms: share(&STORMS),
        rain,
        fog: share(&FOG),
        clouds: share(&CLOUDS),
        less_fog: less(&FOG),
        less_clouds: less(&CLOUDS),
        // Without a share for rain it says nothing.
        rain_wet_season: RAIN_WHERE.load(Ordering::Relaxed) == 2 && rain.is_some(),
        florida: false,
        // Up to 300, unlike the shares.
        dry_rain: u32::try_from(DRY_RAIN.load(Ordering::Relaxed)).ok().filter(|&p| p != 100),
    }
}

/// When snow falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SnowWhen {
    Off,
    /// Winter 1 and Winter 2.
    Winter,
    Always,
}

/// The F10 menu's falling snow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Snow {
    pub when: SnowWhen,
    /// How often in 100 a dry or cloudy weather brings snow.
    pub dry: u32,
    /// How often in 100 a rain is snow instead.
    pub rain: u32,
    /// White Christmas: snow all day from 24 to 26 December.
    pub christmas: bool,
    /// Missions and cutscenes get the snow too.
    pub missions: bool,
}

/// The F10 menu's falling snow choices.
pub(crate) fn snow() -> Snow {
    Snow {
        when: match SNOW_WHEN.load(Ordering::Relaxed) {
            1 => SnowWhen::Winter,
            2 => SnowWhen::Always,
            _ => SnowWhen::Off,
        },
        dry: SNOW_DRY.load(Ordering::Relaxed).into(),
        rain: SNOW_RAIN.load(Ordering::Relaxed).into(),
        christmas: WHITE_CHRISTMAS.load(Ordering::Relaxed),
        missions: SNOW_MISSIONS.load(Ordering::Relaxed),
    }
}

/// Whether a weather may come from any season, not only from the one it is.
pub(crate) fn weathers_from_every_season() -> bool {
    EVERY_SEASON.load(Ordering::Relaxed)
}

/// Whether the missions' own weathers come in free roam too.
pub(crate) fn mission_weathers() -> bool {
    MISSION_WEATHERS.load(Ordering::Relaxed)
}

/// The season of the last session goes on, until its days are over.
pub(crate) fn keep_season() -> bool {
    match NEW_SEASON_AFTER.load(Ordering::Relaxed) {
        0 | 3 => true,
        _ => false,
    }
}

/// Each load draws a new season.
pub(crate) fn season_by_load() -> bool {
    NEW_SEASON_AFTER.load(Ordering::Relaxed) == 2
}

/// How long after the clock jumps in a sleep through the night the new season and
/// weather come in, in ms.
pub(crate) fn sleep_delay_ms() -> u32 {
    match SLEEP_DELAY_MS.load(Ordering::Relaxed) {
        0 => u32::from(SLEEP_DELAY_DEFAULT_MS),
        v => u32::from(v),
    }
}

/// The F10 menu's season length in in-game days; `None` when left at default.
pub(crate) fn season_days() -> Option<i32> {
    match SEASON_DAYS.load(Ordering::Relaxed) {
        0 => None,
        v => Some(i32::from(v)),
    }
}

/// Counts the times the F10 shuffle choice was changed (wraps): a new count
/// asks for a new season now.
pub(crate) fn season_shuffles() -> u8 {
    SHUFFLES.load(Ordering::Relaxed)
}

/// The F10 weather preview tool: whether it is on, and a count of its
/// changes (each new count: the next weather kind).
pub(crate) fn weather_preview() -> (bool, u8) {
    (PREVIEW_CHOICE.load(Ordering::Relaxed) != 0, PREVIEW_STEPS.load(Ordering::Relaxed))
}

/// Which of the season choices (on, off, then the shares) season `rank` has.
pub(crate) fn season(rank: u8) -> u8 {
    SEASON_CHANCE[usize::from(rank & 7)].load(Ordering::Relaxed)
}

/// The weather the F10 picker shows (a name as `engine::sky` has it, any
/// case), held until it is put to off; `None` when off.
pub(crate) fn weather_pick() -> Option<&'static str> {
    let at = usize::from(PICK.load(Ordering::Relaxed)).checked_sub(1)?;
    let pick = SETTINGS.iter().find(|s| s.target == Target::WeatherPick)?;
    pick.choices.iter().filter(|c| c.value >= 1.0).nth(at).map(|c| c.text)
}

/// The seasons (bit = rank 0 to 7) the season modes may pick: all but those
/// switched off in F10, and never none.
pub(crate) fn seasons_allowed() -> u8 {
    let allowed = (0..8u8).filter(|&r| season(r) != 1).fold(0u8, |m, r| m | 1 << r);
    if allowed == 0 { u8::MAX } else { allowed }
}

/// The seasons that are to come exactly this often, in 100 (`None`: as the
/// season mode has it).
pub(crate) fn season_shares() -> [Option<u32>; 8] {
    std::array::from_fn(|r| {
        let at = usize::from(season(r as u8));
        at.checked_sub(2).and_then(|i| SEASON_SHARES.get(i)).copied()
    })
}

/// A share choice as stored: its percent, -1 for "less", else the default.
fn share_value(value: Option<f64>) -> i16 {
    value.map_or(SHARE_DEFAULT, |v| if v < 0.0 { SHARE_LESS } else { v.round().clamp(0.0, 100.0) as i16 })
}

fn percent(v: f64) -> u8 {
    v.round().clamp(0.0, 100.0) as u8
}

/// A season's choice (1 on, 0 off, else a percent) as the index of its place in
/// `SEASON_CHANCES`.
fn season_choice(value: Option<f64>) -> u8 {
    match value.map(|v| v.round() as i32) {
        Some(0) => 1,
        Some(10) => 2,
        Some(25) => 3,
        Some(50) => 4,
        Some(75) => 5,
        Some(100) => 6,
        _ => 0,
    }
}


/// What stands under the title of the menu's Weather page: the weather and season now, a line each. Empty: nothing is known.
static WORLD_LINE: Mutex<String> = Mutex::new(String::new());
/// The engine's part of it is in.
static HOOKED: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_hooked(on: bool) {
    HOOKED.store(on, Ordering::Relaxed);
}

pub(crate) fn hooked() -> bool {
    HOOKED.load(Ordering::Relaxed)
}

pub(crate) fn set_world_line(line: String) {
    *WORLD_LINE.lock().unwrap_or_else(PoisonError::into_inner) = line;
}

pub(crate) fn world_line() -> String {
    WORLD_LINE.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Whether an option is one of these.
pub(crate) fn is(target: Target) -> bool {
    SETTINGS.iter().any(|s| s.target == target && s.page == larp_game::settings::Page::Weather) && target != Target::RainFix
}

/// What versions before wrote into the file, as it is called now.
pub(super) fn todays(target: Target, value: &str) -> &str {
    match (target, value.trim().to_ascii_lowercase().as_str()) {
        (Target::Fog | Target::Clouds, "none") => "0%",
        (Target::Fog | Target::Clouds | Target::Storms | Target::Rain, "vanilla") => "default",
        (Target::Hurricanes, "on") => "rare",
        (Target::WeatherPick, "pastel sky") => "high pressure",
        (Target::WeatherSeasons, "florida") => "florida overhaul",
        (Target::WeatherSeasons, "random") => "random jumps",
        _ => value,
    }
}

/// Keeps what the player chose for one of them.
pub(super) fn tell(target: Target, value: Option<f64>) {
    match target {
        Target::WeatherSeasons => WEATHER_SEASONS.store(value.map_or(0, |v| v as u8), Ordering::Relaxed),
        Target::RainChance => {
            RAIN_CHANCE.store(value.map_or(u8::MAX, |v| (v * 100.0).round().clamp(0.0, 100.0) as u8), Ordering::Relaxed)
        }
        Target::Hurricanes => {
            HURRICANES.store(value.map_or(0, |v| 1 + v.round().clamp(0.0, 100.0) as u8), Ordering::Relaxed)
        }
        Target::RainLength => {
            RAIN_LENGTH.store(value.map_or(0, |v| (v * 10.0).round().clamp(10.0, 50.0) as u8), Ordering::Relaxed)
        }
        Target::DayLength => {
            DAY_LENGTH.store(value.map_or(0, |v| (v * 100.0).round().clamp(25.0, 1000.0) as u16), Ordering::Relaxed)
        }
        Target::NightLength => {
            NIGHT_LENGTH.store(value.map_or(0, |v| (v * 100.0).round().clamp(25.0, 1000.0) as u16), Ordering::Relaxed)
        }
        Target::Fog => FOG.store(share_value(value), Ordering::Relaxed),
        Target::Clouds => CLOUDS.store(share_value(value), Ordering::Relaxed),
        Target::Storms => STORMS.store(share_value(value), Ordering::Relaxed),
        Target::Rain => RAIN.store(share_value(value), Ordering::Relaxed),
        Target::RainWhere => RAIN_WHERE.store(value.map_or(0, |v| 1 + v.round().clamp(0.0, 1.0) as u8), Ordering::Relaxed),
        Target::NewSeasonAfter => {
            NEW_SEASON_AFTER.store(value.map_or(0, |v| 1 + v.round().clamp(0.0, 2.0) as u8), Ordering::Relaxed)
        }
        Target::DryRain => {
            DRY_RAIN.store(value.map_or(SHARE_DEFAULT, |v| v.round().clamp(0.0, 300.0) as i16), Ordering::Relaxed)
        }
        Target::FallingSnow => SNOW_WHEN.store(value.map_or(0, |v| v.round().clamp(0.0, 2.0) as u8), Ordering::Relaxed),
        Target::SnowDry => SNOW_DRY.store(value.map_or(SNOW_DRY_DEFAULT, percent), Ordering::Relaxed),
        Target::SnowRain => SNOW_RAIN.store(value.map_or(0, percent), Ordering::Relaxed),
        Target::WhiteChristmas => WHITE_CHRISTMAS.store(value.is_some_and(|v| v >= 0.5), Ordering::Relaxed),
        Target::SnowMissions => SNOW_MISSIONS.store(value.is_some_and(|v| v >= 0.5), Ordering::Relaxed),
        Target::WeathersFrom => EVERY_SEASON.store(value.is_none_or(|v| v >= 0.5), Ordering::Relaxed),
        Target::MissionWeathers => MISSION_WEATHERS.store(value.is_some_and(|v| v >= 0.5), Ordering::Relaxed),
        Target::SleepDelay => SLEEP_DELAY_MS.store(value.map_or(0, |v| (v * 1000.0).round().clamp(1.0, 20_000.0) as u16), Ordering::Relaxed),
        Target::SeasonDays => SEASON_DAYS.store(value.map_or(0, |v| v.round().clamp(1.0, 30.0) as u8), Ordering::Relaxed),
        Target::SeasonOn(rank) => {
            SEASON_CHANCE[usize::from(rank & 7)].store(season_choice(value), Ordering::Relaxed);
        }
        Target::WeatherPreview => {
            let choice = value.map_or(0, |v| v.round().clamp(0.0, 2.0) as u8);
            if PREVIEW_CHOICE.swap(choice, Ordering::Relaxed) != choice {
                PREVIEW_STEPS.fetch_add(1, Ordering::Relaxed);
            }
        }
        Target::WeatherPick => PICK.store(value.map_or(0, |v| v.round().clamp(0.0, 255.0) as u8), Ordering::Relaxed),
        Target::ShuffleSeason => {
            // Any change counts; one while loading is before the weather's first
            // look (`engine::weather`), so it shuffles nothing.
            let choice = value.map_or(0, |v| v.round().clamp(0.0, 2.0) as u8);
            if SHUFFLE_CHOICE.swap(choice, Ordering::Relaxed) != choice {
                SHUFFLES.fetch_add(1, Ordering::Relaxed);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_choices_reach_the_weather_code_whole() {
        let def = |key: &str| SETTINGS.iter().find(|s| s.key == key).unwrap();
        let set = |key: &str, text: &str| {
            let def = def(key);
            let pick = super::super::choice(def, text).unwrap_or_else(|| panic!("{key} = {text}"));
            tell(def.target, pick.map(|i| def.choices[i].value));
        };
        // More than the mod's own is not cut to a share's 100%.
        for (text, want) in [("300%", Some(300)), ("150%", Some(150)), ("0%", Some(0)), ("100%", None), ("default", None)] {
            set("dry_season_rain", text);
            assert_eq!(weather_types().dry_rain, want, "{text}");
        }
        let default = Snow { when: SnowWhen::Off, dry: 15, rain: 0, christmas: false, missions: false };
        assert_eq!(snow(), default);
        for (key, text) in [
            ("falling_snow", "winter only"), ("snow_in_dry_weather", "35%"), ("snow_instead_of_rain", "100%"),
            ("white_christmas", "on"), ("snow_in_missions", "on"),
        ] {
            set(key, text);
        }
        assert_eq!(snow(), Snow { when: SnowWhen::Winter, dry: 35, rain: 100, christmas: true, missions: true });
        set("falling_snow", "every season");
        assert_eq!(snow().when, SnowWhen::Always);
        for key in ["falling_snow", "snow_in_dry_weather", "snow_instead_of_rain", "white_christmas", "snow_in_missions"] {
            set(key, "default");
        }
        assert_eq!(snow(), default);
        assert!(weathers_from_every_season() && !mission_weathers());
        set("weathers_from", "their season");
        assert!(!weathers_from_every_season());
        set("weathers_from", "default");
        // The picker's name before the game's own was known.
        set("weather_pick", "pastel sky");
        assert_eq!(weather_pick(), Some("high pressure"));
        set("weather_pick", "off");
        assert_eq!(weather_pick(), None);
    }

    #[test]
    fn what_older_files_say_is_understood() {
        let said = |key: &str, text: &str| {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            super::super::choice(def, text).unwrap_or_else(|| panic!("{key} = {text}")).map(|i| def.choices[i].text)
        };
        assert_eq!(said("weather_seasons", "florida"), Some("florida overhaul"));
        assert_eq!(said("weather_seasons", "Random"), Some("random jumps"));
        assert_eq!(said("fog", "none"), Some("0%"));
        assert_eq!(said("storms", "vanilla"), None);
        assert_eq!(said("hurricanes", "on"), Some("rare"));
    }
}
