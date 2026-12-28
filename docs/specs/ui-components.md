# UI components

Every screen, overlay, dialog and the plugin editor is to be built from `crates/nord-gui/src/modern_ui/components`, which reads colours, sizes, radii and type from `modern_ui/theme`. A style preset is then data only: a set of token values.

## 1. The rule and its check

`python tools/check_ui_components.py` (CI) counts, per file, raw `egui` controls, windows and frames (`widget`), literal colours (`colour`) and literal sizes (`size`) outside `components/` and `theme/`. `tools/ui-components-baseline.txt` lists what remains and may only shrink. A file that improves must lower its line (`--write`). The only exceptions are the paths in the script's `EXEMPT`, each with its reason. The work ends when the baseline is empty.

It counts text patterns: it does not see a literal passed through a local `const`, or a helper that wraps a raw widget outside `components/`. Review covers those.

## 2. What exists (`components/`)

`Chip`, `PrimaryButton`, `Select`, `Knob`, `Fader`, `Drawbar`, `LayerButton`, `LayerPower`, `PowerButton`, `LedDot`, `MorphPill`, `Scope`, `SoundField`, `ZoneButtons`, `PedalFlags`, `OctaveStepper`, icon buttons (`Close`, `Gear`, `Theme`, `Undo`, `Star`, `Step`), `Panel`, `SectionCard`, `SpacedRow`, badges.

## 3. Gap list (2026-12-28, `main`)

46 files: 129 `widget`, 64 `colour`, 510 `size`.

| Area | Files | widget | colour | size |
|---|---|---|---|---|
| Dialogs (browser, save, setup, Memory Protect) | 5 | 41 | 3 | 120 |
| Settings | 4 | 26 | 3 | 115 |
| Footer and keybed | 2 | 5 | 33 | 74 |
| Top bar, banner, ribbon | 6 | 18 | 6 | 85 |
| Other `modern_ui` | 5 | 15 | 8 | 26 |
| Outside `modern_ui` (update, OS file, pickers) | 8 | 17 | 7 | 15 |
| Effects bay | 2 | 2 | 4 | 26 |
| Synth bay | 8 | 2 | 0 | 20 |
| Piano bay | 1 | 1 | 0 | 20 |
| Organ bay | 3 | 0 | 0 | 9 |
| Shared bay parts | 1 | 1 | 0 | 0 |
| Plugin editor | 1 | 1 | 0 | 0 |

Components still missing:

| Component | Replaces |
|---|---|
| Text styles and spacing tokens | the literal `.size(..)`, `add_space(..)`, margins and radii (most of `size`) |
| `Button` (plain, one height) | `egui::Button`, `ui.button`, `small_button` |
| `Segmented` | hand-made segmented switches (layout, wheels / XY, bend range, browser scopes) |
| `Field` (text, number) | `egui::TextEdit`, `egui::DragValue` |
| `Toggle`, `Slider` | `ui.checkbox`, `egui::Slider`, the hand-made UI scale slider |
| `Dialog` (title, X at the top right, body) | the `egui::Window` / `Modal` of each dialog |
| `Menu` (context and overflow) | `menu_button`, `context_menu` bodies |
| `ColourSwatch` | `color_edit_button` |
| `Keybed`, `Wheel`, `XyPad`, `ZoneRail`, `Meter`, `Toast` | painted by hand with literal colours in the screens |

## 4. Plan

One pull request per area, each lowering the baseline and reporting the new count, with no visual change in the default theme (before and after pictures compared). A fix of a reported problem is shown before and after.

| Step | Content |
|---|---|
| 1 | This list and the check |
| 2 | Tokens for text and spacing; `Button`, `Segmented`, `Field` |
| 3 | `Dialog`, `Menu`; the four dialogs |
| 4 | Settings (`Toggle`, `Slider`, `ColourSwatch`) |
| 5 | Top bar, banner, ribbon |
| 6 | Footer and keybed (`Keybed`, `Wheel`, `XyPad`, `ZoneRail`) |
| 7 | The bays |
| 8 | Outside `modern_ui` and the plugin editor; empty baseline |

Steps 2 onward are planned to start after the UI stack (#1833, #1906, #1916, #1926) merges: it already moves many of these literals into tokens and theme accessors, and migrating on `main` first would conflict in most files. The baseline is measured again then, and only goes down.

`nord-manager` (the separate library manager app) is not counted.

## 5. Adding a component

1. One module in `components/`, typed props, `show(ui) -> Shown`, no writes to panel state.
2. Colours, sizes, radii and type from `theme` accessors and `theme/tokens.rs`; a new token carries its provenance tag.
3. An accessibility name (`name_button`, `name_slider`) and a `tag` when it has an inventory id.
4. A state in the gallery and its text snapshot (`UPDATE_SNAPSHOTS=1`).

## 6. Adding a style preset

Presets arrive with the style work (#1916, #1926): a preset is a `Skin` value of tokens, or a saved `UserStyle`. A component that reads only tokens needs no change for a new preset.
