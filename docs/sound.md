# Sound

What the game plays, when, and where the sounds come from. Sound only reports. It never changes the
simulation, and saved campaigns contain nothing about it.

## Settings

**Settings → Sound** has a master volume and separate volumes for buttons and orders, for news and
events, and for the background. Changes apply at once and are saved. **Test** plays an example. The
speaker button beside the clock, or **V**, mutes everything. By default the game is also silent while
its window is in the background.

Without a sound card the game runs in silence. If a card disappears, the game looks for another a few
times and then stays silent until you change a sound setting.

## Under your hand

| When | Sound |
| --- | --- |
| Button, slider | Wooden key; one notch of a ratchet |
| Screen opened, changed, closed | Drawer; folder; drawer |
| Country selected | Pin set in the map |
| Order accepted, refused | Stamp; two dull knocks |
| Speed 1–5, pause | Clock beat, higher for each faster speed; the clock caught |
| Campaign saved, begun or loaded | Book closed; book opened |

Hovering makes no sound.

## In the world

From most to least important:

| Cue | When | Also shown |
| --- | --- | --- |
| Nuclear catastrophe | A war ends in one | News |
| War | War is declared | Full card or news |
| Coup or revolution | It begins, or a government falls | News |
| Brink | A crisis or a nuclear standoff reaches it | Full card or news |
| Peace | A war ends, or your terms are signed | Full card or news |
| Crisis | One breaks out or enters its second phase | Full card or news |
| Achievement | Achievement or ambition fulfilled | Full card |
| Treaty broken | A treaty is broken, an ally leaves, relations are cut | News |
| Election | Results at home | News |
| Serious alert | A red alert appears, sanctions hit you, officers meet in private | Alert or news |
| Treaty signed | Signed or renewed, or a crisis is settled | News |
| Decision | One waits for you | Window |
| Law passed, law failed | A law or referendum at home | News |
| Agenda | One is complete | News |
| Spies | Agents are caught, on either side | News |
| Battle | Weekly battles, occupations, garrisons attacked | News |
| Protest | Marches, strikes | News |
| Technology, building | Research or construction complete | News |
| Letter | An offer or a message waits for you | Window |
| Alert | An amber alert appears | Alert |

News from elsewhere is heard only for wars, peace, crises, broken treaties, fallen governments and
nuclear danger, at half strength.

After a long advance, or at full speed, only the weightiest report is heard, with at most one more
behind it. A greater event may interrupt a smaller one, never the reverse, and each cue rests before
it repeats. Battles rest longest, at 45 seconds.

The background is a quiet map room. It grows tense while you are in a crisis and turns to distant guns
while you are at war, and it steps back when an event sounds.

## Where the sounds come from

The instruments are recordings from two libraries released under CC0 1.0: the
[Versilian Community Sample Library](https://github.com/sgossner/VCSL) and
[VS Chamber Orchestra: Community Edition](https://github.com/sgossner/VSCO-2-CE). Paper, pens, crowds
and rumble are synthesised. [`scripts/build_sounds.py`](../scripts/build_sounds.py) turns them into the
files the game ships. The [manifest](../crates/desktop/assets/sounds/manifest.json) lists every file
with its checksum, and every recording with its address, creator, licence and checksum.

```sh
python3 scripts/build_sounds.py --validate                 # files match the manifest
python3 scripts/build_sounds.py --check                    # also peaks, loudness and edges
python3 scripts/build_sounds.py --preview DIR              # every sound in one file
python3 scripts/build_sounds.py --sources DIR --only war   # rebuild; fetches missing recordings
```

## Not done

- There is no music and there are no voices.
- Nobody has judged the sounds by ear yet. Levels, edges and spectra were measured.
- Cues follow the English wording of reports. A test fails if the rules drop a phrase the game listens
  for, but a new kind of report stays silent until it is added in `crates/desktop/src/audio/listen.rs`.
- Sounds are not placed left or right by where they happen on the map.
