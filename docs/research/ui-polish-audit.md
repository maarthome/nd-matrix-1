# UI polish audit of the Modern UI

- **Checked:** 2026-12-27
- **Sources:** screenshots of `nd-matrix-1 --screenshot` under Xvfb at scale 2 (1280x800, 1512x945, 1728x1080, 1920x1080; layouts Auto, Inline, 2x2, Tabs; light theme; settings and browser), control rectangles from AccessKit (`egui_kittest`), and the public references of section 1.
- **Question:** which alignment, position, spacing, size, clipping and grouping defects does the Modern UI have, and which are fixed without redesigning it?

## 1. References on layout and grouping

Only text descriptions were used. No third-party art, branding or image is copied or committed.

| Reference | What it shows | Used for |
|---|---|---|
| [Apple, Vintage B3 interface](https://help.apple.com/logicpro-instruments/mac/10.1/en.lproj/lgsiba908dd4.html) | Drawbars in the main area; vibrato, drive and percussion together in one control strip under them; rotary speed along the lower edge | Organ: one labelled row per function, drive kept with the effect it drives |
| [Spectrasonics, Keyscape custom controls](https://support.spectrasonics.net/manual/Keyscape/11/en/topic/custom-controls) | The main page groups controls into named categories (Mix, Performance, Timbre, FX) | Keep captions in front of each group, on one column |
| [u-he, Diva](https://u-he.com/products/diva/) | Modules presented in signal order: oscillators, filters, envelopes, effects | Synth bay already follows it; no move |
| [Nord Stage 4 product page](https://www.nordkeyboards.com/products/nord-stage-4) | Separate Organ, Piano, Synth and Effects sections, a fader per layer | The four bays stay; no control changes section |
| [WCAG 2.2, 2.5.8 Target Size (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) | 24 by 24 CSS pixels, or enough spacing | Hit target list in the UX test |

The B-3X, VB3-II, Arturia B-3 V, Pianoteq and Analog Lab manuals were searched but their layout chapters were not read, so nothing here rests on them.

## 2. Defects

Crops are before and after pairs of this app under `docs/img/gui/`.

| # | Defect (before) | Crop | Result |
|---|---|---|---|
| 1 | Organ: Drive knob hangs under the Rotary row, far from the chips, and stretches the panel | [organ](../img/gui/polish-organ.png) | Fixed: own column beside the Model and Rotary rows, centred on the pair |
| 2 | Organ: Model and Rotary chips start at different x (146.5 and 151.1 pt) | organ | Fixed: one caption column |
| 3 | Organ: captions sit 1.5 pt off the centre of their chips | organ | Fixed |
| 4 | Organ: Vib/Chorus and Percussion chips are right aligned while Model and Rotary are left aligned; in Tabs the caption and its chips are 1700 pt apart | organ | Fixed: chips follow the caption, same order |
| 5 | Effects: EQ knobs 22 pt, Delay knobs 24 pt, Comp and Reverb 26 pt, so labels of one row differ by up to 4 pt | [effects](../img/gui/polish-effects.png) | Fixed: one 24 pt size |
| 6 | Effects: the Comp amount knob is left aligned while the others are centred | effects | Fixed |
| 7 | Effects: the two cards of a row end at different heights; the AMP / EQ header is 2 pt lower than DELAY | effects | Fixed |
| 8 | 2x2: Organ and Piano cards end at different heights (16 pt at 1512) | [bay rows](../img/gui/polish-bay-rows.png) | Fixed: both take the taller content |
| 9 | Top bar: the Master knob sits 2 pt above the buttons | [bars right](../img/gui/polish-bars-right.png) | Fixed |
| 10 | Ribbon: MORPH 2 pt above the pills, the right group 1 pt below | [bars](../img/gui/polish-bars.png) | Fixed: one 24 pt row |
| 11 | Chips 21 pt beside a 22 pt preset field and power button | bars | Fixed: chips 22 pt |
| 12 | Footer: the keybed ends about 11 pt above the expression module | [footer](../img/gui/polish-footer.png) | Fixed: the keys fill down to it |
| 13 | Light theme: "Piano Library Not Loaded" is white on white, Quick Setup stays dark, unlit LEDs are black | [light piano](../img/gui/polish-light-piano.png) | Fixed |
| 14 | Preset browser toolbar: search, scope tabs and buttons have three heights | [browser](../img/gui/polish-browser.png) | Fixed: 26 pt |
| 15 | Settings: a window coloured band above and below the header line; an em dash in the title | [settings](../img/gui/polish-settings.png) | Fixed |
| 16 | Inline layout and Auto under 2140 pt: the Effects bay is off screen and needs horizontal scroll | | Left: by design (`min_width` 2120); fit to 14 inch screens is issue #1779 |
| 17 | At 1280x800 and 1512x945 the Synth and Effects bays are under the footer and need vertical scroll | | Left: issue #1779 owns the fit; #1793 shrinks the plugin window |
| 18 | Piano empty state and the 2x2 rows leave large empty areas in tall windows | bay rows | Left: filling them is a layout redesign |
| 19 | Drawbars do not spread over the panel in wide windows | | Left: the gap is capped on purpose (`clamp(3, 26)`) |
| 20 | Many controls are under 24 by 24 pt (chips 22 pt high, zones 15x16) | | Left and listed in `tests/snapshots/small_targets.txt`; 24 pt chips would push more of the bays under the footer |
| 21 | Effects header: the Pno/Org/Syn/Glb segments have no accessibility name | | Left: #1813 edits that block |

The open PRs named in the task: #1776, #1777 and #1778 are merged, so their fixes (program name under the tag, overlaps at the minimum window, footer zone text) were already in the screenshots. #1788, #1791, #1793 and #1798 fix no defect of this list.

## 3. Moves and their reasons

| Move | Reason |
|---|---|
| Rotary Drive to a column beside Model and Rotary | It drives the rotary speaker section; it must stay next to that group without hanging below it |
| Vib/Chorus and Percussion chips from the right edge to the caption column | Label and controls stay together at every width; rows of one panel read in one direction |
| Comp amount knob from the left edge to the card centre | Same place as the knobs of the other effect cards |

No control changes section and the order inside every row is unchanged.

## 4. Controls that appear twice

| Control | Places | Verdict |
|---|---|---|
| Open the setup wizard | Top bar Setup, banner, Piano empty state, browser empty state, Settings "Guided Setup..." | Kept: the top bar one is permanent, the banner and empty states leave once the files load, the Settings one is the way back from Settings |
| Load a sound bank | Piano empty state, Settings library tab | Kept: the empty state is a shortcut into the same tab |
| Effects focus | `FX` chip of each bay, Pno/Org/Syn/Glb in the Effects header | Kept: the chip is the shortcut from the section, as the section's effect button on the instrument |
| New program | Top bar "+ New", browser "+ New" | Kept: the browser one saves a new user preset |
| Drive | Organ rotary drive, Synth oscillator drive, Amp drive | Not duplicates: three parameters |

No duplicate is clearly unjustified, so none was removed.

## 5. Do the open control PRs move existing controls?

Control rectangles of `feat/control-coverage` (the base of both, 172 controls) against each branch, at 1280, 1512 and 1920 wide, 1600 high. Offsets in points at 1512.

| Branch | Moved or resized | What |
|---|---|---|
| `feat/controls-effects` (#1813) | 19 | Fdbk +65 x, +27 y and Delay Mix +33 x, +27 y (a second Delay header row and a Tempo knob); Low -12, Mid -25, High -38, Drv +14 x, all +4 y and 2 smaller; Comp and Reverb rows +25 y (13 controls). 16 controls added, none removed |
| `feat/controls-organ` (#1820) | 3 | Slow, Fast, Close move 13.5 down (Fast -6 x, Close +150 x); "Stop" is replaced by "Stop Mode"; 4 added. The ROTARY caption no longer shares a centre line with its chips |

## Implications

- Sizes of bars, chips, small knobs and the caption column are tokens (`theme/tokens.rs`); `tests/ux_geometry.rs` fails when they drift.
- A move shows as a diff of `tests/snapshots/modern_1512.txt`.

## Follow-ups

- Issue #1779: make the four bays fit 14 inch screens without scrolling.
- Give the Effects focus segments accessibility names after #1813.
- Read the layout chapters of the organ and piano plugin manuals before any larger regrouping.

## 6. Second pass: the pixel grid (2026-12-27)

Source: every control rectangle and painted shape of the screen at 1512x1600 (egui_kittest), and screenshots at scale 1 and 2. Comparisons: [overview](../img/gui/pp-overview.png), [layer strips](../img/gui/pp-layer-strips.png), [selects](../img/gui/pp-selects.png), [card grid](../img/gui/pp-card-grid.png), [footer](../img/gui/pp-footer.png).

| # | Defect | Measured before | Now | Test (`tests/ux_geometry.rs`) |
|---|---|---|---|---|
| 22 | Effects cards were 4 pt wider than their column, so the console was wider than the window | Effects card right 1506, Piano 1502, at 1512 | equal | `cards_share_one_margin_and_one_gutter` |
| 23 | Gutter between bay rows differed from the gutter between columns; the second row started on a half point | 13 pt and 10 pt; top 783.5 | 10 pt both, whole points | same |
| 24 | Cards sat 1 pt outside the bar content | 10 pt and 11 pt | 11 pt | same |
| 25 | Banner dismiss button did not end where the top bar ends | 2 pt short | equal | `the_right_ends_of_the_bars_line_up` |
| 26 | Layer power button off the centre of its letter and fader | 1 pt | centred | `layer_columns_are_centred_and_the_bays_share_a_content_edge` |
| 27 | Content beside the Organ and Synth layer strips started at different x | 4 pt | equal (`STRIP_COLUMN`) | same |
| 28 | Octave `+` half a point below `-` | 0.5 pt | equal, both 18x18 | same |
| 29 | Select pills 24 pt high beside 22 pt chips | 2 pt | painted 22 pt (`SELECT_FACE`), hit area stays 24 pt | `selects_and_chips_of_a_row_look_one_height` |
| 30 | Rotary stop select 1 pt below its chips | 1 pt | same centre line | same |
| 31 | `HIDE KEYS` 2 pt below the footer status line | 2 pt | same centre line | `the_footer_status_bar_is_on_one_line` |

Not changed: controls under 24 pt (defect 20), and chip widths that follow their text and so fall on fractions of a point.
