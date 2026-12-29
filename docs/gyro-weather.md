# Gyro aiming and Dynamic Weather & Seasons

This build adds both to Tequila. Both ways to run the game have them, the classic engine and the native PC version, with the same options and the same `settings.ini`. In the native version the Weather page is in the F10 menu, and in the F1 menu as a tab.

## Gyro aiming

For DualShock 4, DualSense and motion pads that SDL supports. Launcher → **Settings** → **Keybinds** → **Gyro aiming**; changes count from the next start.

| Option | What it does |
|---|---|
| **Gyroscope Aiming** | Turn the controller to move the camera. Off by default. |
| **Gyro Activation** | On foot and as a passenger: while L2 is held, while a weapon is held, either of the two, or always. |
| **Driving Gyro** | R3 turns it on and off, it works while L2 is held, or it is off. |
| **Gyro Space** | Player space (around gravity), world space or the pad's own axes. |
| **Sensitivity, smoothing, stabilization, deadzone, acceleration** | Fine tuning; the defaults suit most pads. |
| **Touchpad Gyro Gate** | The camera turns only while a finger is on the touchpad. |
| **Gyro Steering** | Tilt the pad to steer vehicles. Tap the touchpad with two fingers to set the centre anew. |

## Seasons (with Dynamic Weather Fix)

With **Dynamic Weather Fix** on (`LARP_WEATHER_FIX=1`), the season no longer stays in Chapter 1's dry season: by default it drifts as *florida overhaul* (below). `LARP_WEATHER_SEASON` (or the F10 menu) picks another mode; `vanilla` keeps the story's seasons.

| Value | Effect |
|---|---|
| `vanilla` | The story's seasons, as the game (Chapter 1 stays in the dry season). |
| `0`–`7` | Hold that season (0 is the dry season the story starts in; 5 and 6 are the wet season). |
| `random` | A new season every `LARP_WEATHER_SEASON_DAYS` in-game days (1–30, default 2), drawn at 06:00. Every season comes up before any repeats, weighted towards the wet season. |
| `florida` | Like `random`, but drawn as Florida weather: the next season is mostly a neighbouring one, so the weather drifts between dry and wet instead of jumping. `LARP_WEATHER_RAIN` sets how often it lands in the wet season: `low` (20%), `normal` (35%, the default), `high` (55%) or a percentage from `0` to `100`. |
| `year` | A compressed calendar year: the seasons in order with their real relative lengths, one year every `LARP_WEATHER_YEAR_DAYS` in-game days (8–365, default 24). |

The season changes only in free roam, never during a mission or while a script holds the weather. Its light changes with it at once, so a new season waits until that is not seen: after a load, when the clock jumps (sleep), after a few seconds inside a building, or at night (00:00–04:00). The weather then fades to the new season over a minute. Changes made in F10 do not wait. Set the variable before starting `tequila.exe` (the launcher passes it through). The log notes each change.

### Dynamic Weather & Seasons options in F10

With **Dynamic Weather Fix** on, the F10 menu's Weather page has these, and they apply at once, without a restart. Left at *default*, the environment variables above count, else the game's own (vanilla) behaviour, except the season mode, which then is *florida overhaul*. The weather choices apply in free roam only: missions, cutscenes and scripts keep the weather they set. Your choices are kept in Tequila's `settings.ini`, never in the game's saves.

| Option | What it does |
|---|---|
| **Weather: seasons** | *florida overhaul* (the default when neither F10 nor `LARP_WEATHER_SEASON` sets a mode; the `florida` mode above: the season drifts month to month, dry to wet and back), *random jumps* (any season) or *vanilla* (the story's season, as the game). Both draw a new season every 2 in-game days at 06:00 (it comes in at the next moment described above), or as **Weather: season length** says. Switching to *vanilla* returns to the story's season at once. |
| **Weather: season length** | 1, 2, 3, 5 or 7 in-game days per season for *florida overhaul* and *random jumps* (default: `LARP_WEATHER_SEASON_DAYS`, else 2). |
| **Weather: shuffle season** | Set it to either choice (*shuffle*, *shuffle again*) to draw a new season at once, without sleeping. Changing the season mode does the same. |
| **Weather: rainy season chance** | For *florida overhaul* and *random jumps*: how often the next season is wet, 0–100% (*random jumps* then goes by this chance instead of its bag). At 0% only the dry winter months (mid-December to March) come. Even at 100% a wet day is not rain all day: the game's own schedule brings storms and clear spells, so pair it with a **rain** share and a longer **rain length** for more rain. It counts from the next season change on; use **Weather: shuffle season** to draw one now. |
| **Weather: rain length** | x1 (as the game), x1.5, x2 or x3. Once rain comes, the weather schedule runs slower, so the rain lasts that many times longer; while it is dry the schedule runs a little faster until it has caught up (at most 4 in-game hours behind). Saves always get the game's own schedule time. |
| **Weather: new season after** | *restart*, *every load* or *its days only* (the default): when a season is drawn out of turn. With *its days only* the season of the last session goes on through a restart or a load until its days are over (kept in `weather-season.txt` beside `settings.ini`, safe to delete); the other two draw a new one. |
| **Weather: dry season rain** | For *florida overhaul*, which lets every season rain and storm (least in winter, with a 48-hour pause after winter rain): how much the dry seasons rain, 0–300% of its own (100%: winter 5%, spring 7–10%, summer 15% of the time). The rainy seasons keep the game's rain. |
| **Weather: change after sleep** | After sleeping through the night: seconds (1–10, default 3.94) until the new season and weather show, to land on the dark moment as you wake. Raise or lower it if you see the change happen. |
| **Weather: hurricanes** | *off* (it only stops these extra hurricanes, the game's own still come), *rare* (the default: some days of the wet season, most likely September and October) or a chance a day (10–100%) in any season. A hurricane rolls in with the weather schedule, in that season's own light, and blends out after its 4 to 7 in-game hours, whatever the rain length. Switched *off*, one that is on blends out too. Whether a day has one goes by its date, so loading the same day again brings it back. |
| **Weather: thunderstorms** / **Weather: rain** | How much of the weather is thunderstorms or rain, 0–100%. Left at *default* the game's own share stays. Over 100% in total with fog and clouds is shared out. |
| **Weather: rain % applies in** | *all seasons* or *rainy seasons only* (Summer 2 and Autumn 1; the other seasons keep their rain). Needs a rain share. |
| **Weather: fog** / **Weather: clouds** | *less* (on about half the days, the same all day) or a share of the weather, 0–100%, for fog and mist or cloudy and overcast weather; the rest gives way to a clear sky. Left at *default* the game's own stays. |
| **Season: Winter 1** to **Season: Autumn 2** | At the bottom of the Weather page, one for each of the eight seasons: *on* (the default; as the season mode draws it), *off* (never picked; at least one season stays on) or a share of the draws, 10–100%. Spring 2 and Summer 2 have a tinted light and leave it at once if it is on while the season changes. |
| **Weather: weathers from** | *every season* (the default): the schedule's weather can be any season's version of the same kind of weather, each with its own light. *their season*: only its own season's, as the game. |
| **Weather: mission weathers** | *on*: the missions' own weathers come in free roam too. *off* by default. |
| **Weather: falling snow** | *off* (the default), *winter only* (Winter 1 and 2) or *every season*: the game's own white hail flakes. Snow does not settle on the ground. While it falls no rain falls or sounds. Never kept in saves, and left alone while another mod uses the same effect. Game 1.0.2.1. |
| **Weather: snow in dry weather** / **Weather: snow instead of rain** | How often a dry or cloudy weather brings snow (0–100%, default 15%) and how often a rain is snow instead (default 0%). They need **falling snow**, or White Christmas. |
| **Weather: white Christmas** | *on*: snow all day from 24 to 26 December in the game, in any season and with **falling snow** off too. |
| **Weather: snow in missions** | *on*: missions that set their own weather get the snow too. *off* by default. |
| **Weather: preview types** | A test tool for free roam: each change (*next*, *next again*) blends to the next weather kind the game's cycle uses, those without a known name first; the F10 line shows its number and kind. *off* gives the weather back to the schedule. |
| **Weather: pick weather** | A test tool for free roam: pick a weather by name (*clear*, *thunderstorm*, *hurricane* and so on, the kinds the game's cycle uses) and it blends in over about 30 seconds and stays until you set it to *off*, then blends back to the schedule. A mission ends it. |
| **Weather: rain fix** | The Rain Fix below, on or off. |
| **Time: day length** / **Time: night length** | 100% (as the game) up to 400%: how long the day (06:00–20:00) and the night (20:00–06:00) last. The weather and the season days stretch with them. Not kept in saves. |

The F10 weather line shows the weather and season, and below it the fix's name, the rain fix and the options in use.

## Rain Fix

In game 1.0.2.1 the weather types the seasons use point at precipitation presets that do not rain, so rain clouds and thunder come but little or nothing falls. **Rain Fix** (`LARP_RAIN_FIX`, or **Weather: rain fix** in F10 and the launcher) gives each wet weather type a closed, grey sky of the game's own with the rain of that kind put in (thunderstorms and hurricanes get the game's own stormy preset as it is) and lets the falling rain follow the weather. Missions and cutscenes keep their own rain. It works on its own or together with the season override. With the Dynamic Weather Fix on, the F10 panel shows the current weather, the season and the rain fix's state under its title. The rain fix is **Enlil**'s (from his ReShade add-on, after KetcappDev's Larp Universal Rain Fix, MIT), part of Tequila. On by default in free roam.
