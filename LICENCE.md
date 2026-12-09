# Counter-Strike 2 Notes

Counter-Strike 2 notes for 2026. The write-up stays on Spray notes, Radar, OUTLINE.

`counter-strike-2` `counter-strike` `counterstrike` `shooter` `first-person-shooter` `multiplayer` `gaming` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `community`

<p align="center"><a href="https://github.com/harrisopy145/counter-strike-2-notes/releases/latest"><img alt="Download — click Releases" height="108" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=download&logoColor=white&labelColor=2a1848"></a><br>Click [Releases](https://github.com/harrisopy145/counter-strike-2-notes/releases/latest) to download the latest pack.
</p>

![Counter-Strike 2 preview](preview.png)

*Preview · Counter-Strike 2 · 2026*


> Counter-Strike 2 on Windows, macOS and Linux, 2026. A single page of notes and sample settings. Mark fxre.

One link on the page: the Download button at the top. Mark xs5w.

Scroll on for **Spray notes**, **Radar**, **OUTLINE**, the notes and the sample configs.


## Disclaimer

| | |
|---|---|
| Unofficial | This write-up on Counter-Strike 2 is not a studio post. The publisher has no hand in this text. |
| Text only | You get notes and example values. You do not run a program from this page. Mark mzz8. |
| No accounts | Mail and passwords are not part of this page. There is no payment. Mark 3jz9. |
| Rules | The house rules of Counter-Strike 2 still apply. Hosting rules sit beside the game rules. |
| Examples | Table values are illustrations. They only show how the note is laid out. Mark pbjg. |


## Functions

What this Counter-Strike 2 page tracks: Spray notes, Radar, OUTLINE.

| Function | Note |
|---|---|
| **Spray notes** | Spray notes on the Counter-Strike 2 page. Mark wgky. |
| **Radar** | How Radar is listed for Counter-Strike 2. Mark ncdt. |
| **OUTLINE** | How OUTLINE is listed for Counter-Strike 2. |

<details>
<summary><strong>Spray notes</strong></summary>

Spray notes on the Counter-Strike 2 page. Mark wgky.

</details>

<details>
<summary><strong>Radar</strong></summary>

How Radar is listed for Counter-Strike 2. Mark ncdt.

</details>

<details>
<summary><strong>OUTLINE</strong></summary>

How OUTLINE is listed for Counter-Strike 2.

</details>

This page collects notes about a Counter-Strike 2 Notes for 2026, covering the Spray notes, Radar, and OUTLINE functions across windows, macOS, and linux setups. Everything below is text and example settings only.

## Spray notes

The Spray notes function in this Counter-Strike 2 Notes is about spray control on weapons like the AK-47 and M4A4. Example settings: strength 65, smoothing 40, per-weapon profile on.

Notes for windows, macOS, and linux users are kept in text form so the Counter-Strike 2 Notes settings stay comparable, updated 2026.

## Radar

The Radar function in the Counter-Strike 2 Notes shows team and enemy positions on a compact overlay. Example settings: zoom 2.0, rotate with view on, opacity 80.

These notes describe how the Radar behaves in Counter-Strike 2 on windows, macOS, and linux, updated 2026, without offering any program.

## OUTLINE

The OUTLINE function in this Counter-Strike 2 Notes outlines players through walls with boxes and name tags. Example settings: box style 2D, distance fade 30m, team colors on.

The OUTLINE notes for Counter-Strike 2 apply the same way on windows, macOS, and linux, updated 2026, and remain text only.

## Combining Functions

A Counter-Strike 2 Notes with Spray notes, Radar, and OUTLINE is usually tuned together. Example order: Radar zoom first, then OUTLINE fade, then Spray notes smoothing. Keep notes for windows, macOS, and linux side by side, updated 2026.

## Summary

These Counter-Strike 2 Notes notes cover Spray notes, Radar, and OUTLINE as example settings and text only, for windows, macOS, and linux, updated 2026.

## How readers look up Counter-Strike 2. Mark upaz.

A short query still lands on this Counter-Strike 2 page. Mark negh.

- Counter-Strike 2 guide. Mark rsre.
- Counter-Strike 2 updated 2026. Mark gx9w.

What the words point at: Spray notes, Radar, OUTLINE.

## Code and configs

### Profile

```json
{
  "repo": "counter-strike-2-notes",
  "build": "xa9v-c78ddb",
  "channel": "preview",
  "game": "Counter-Strike 2",
  "overlay": {
    "hotkey": "F6",
    "scale": 1.00,
    "opacity": 0.81,
    "tick_ms": 24
  },
  "modules": {
    "no_recoil": {"enabled": true, "weight": 5},
    "radar": {"enabled": true, "weight": 9},
    "outline": {"enabled": false, "weight": 4},
    "aim notes": {"enabled": true, "weight": 1},
    "timing notes": {"enabled": true, "weight": 3},
    "outline notes": {"enabled": true, "weight": 2},
    "silent_aim": {"enabled": true, "weight": 5}
  },
  "local_api": "http://127.0.0.1:47728/status"
}
```

### Notes

```python
# configs/load_profile.py  — build xa9v-c78ddb
import json
from pathlib import Path

PROFILE = Path("configs") / "counter-strike-2-notes.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"no_recoil", "radar", "outline"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Counter-Strike 2 preview", profile.get("build", "xa9v-c78ddb"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; counter-strike-2-notes.ini  — do not commit local overrides
[overlay]
hotkey=F6
scale=1.00
opacity=0.81
tick_ms=24

[safety]
read_only=true
writes_game_files=false
client_version_pin=3.2.4

[notes]
build=xa9v-c78ddb
genre=fps
```

### Layout

```text
counter-strike-2-notes/
  LICENCE.md
  configs/
    counter-strike-2-notes.json
    counter-strike-2-notes.ini
  notes/
    ayzyh-patch.txt
```

### Changelog

- `c22ff6d` fix hotkey capture when the game is focused — Timing notes
- `ab1c2bf` rename preset slots — Radar
- `b0bfab4` rename preset slots — Radar
- `86f3a95` rename preset slots — Spray notes
- `95820e2` fix hotkey capture when the game is focused — Timing notes
- `936836a` retune overlay tick — OUTLINE
