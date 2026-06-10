# bevy_toon_ui

Flat, hard-edge UI primitives for Bevy — dark theme with colored outlines, gloss overlays, and reusable widgets.

Ported from the UI layer of the `fatal_crossing` project into a standalone library.

## Quick Start

```toml
[dependencies]
bevy_toon_ui = { git = "https://github.com/muzapparjan/bevy_toon_ui" }
```

```rust
use bevy::prelude::*;
use bevy_toon_ui::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ToonUiPlugin)
        .add_systems(Startup, setup_ui)
        .run();
}

fn setup_ui(mut commands: Commands) {
    let frame = widgets::spawn_ui_frame(&mut commands);

    commands.entity(frame.content).with_children(|grid| {
        // Use built-in panel presets ...
        widgets::spawn_resource_panel(grid);
        // ... or build custom layouts with the low-level helpers
    });
}
```

## Run Demo

```bash
cargo run --example demo
```

## Modules

| Module | Description |
|---|---|
| `theme` | Color palette, font helpers, layout constants |
| `components` | Shared component markers: `ButtonPalette`, `ClickAction`, `UiTab`, `UiState`, etc. |
| `controls` | Interactive controls: dropdown (with scroll + gold thumb), slider (drag track) |
| `widgets` | Reusable UI panels: shadow box, titled panel, resource bar, currency token, stat row, item slot, skill slot, quest item, tab button, modal box, loading bar, toast |
| `interactions` | System logic: button palette updates, click-action dispatch, tab/modal/dropdown sync, loading animation, toast lifecycle |

## Plugin Systems

`ToonUiPlugin` registers all systems in the `Update` schedule:

**Every frame (chained):**
1. `update_button_palette` — Interaction-driven button recoloring
2. `handle_click_actions` — `ClickAction` event dispatch
3. `handle_dropdown_trigger_clicks` — Open/close dropdown on trigger press
4. `close_dropdown_on_option_click` — Close on selection
5. `handle_slider_inputs` — Mouse drag on slider tracks
6. `sync_simple_dropdown_state` — Show/hide dropdown markers
7. `sync_tab_state` — Tab panel visibility + button styling
8. `sync_modal_state` — Modal overlay visibility
9. `controls::sync_dropdown_state` — Advanced dropdown trigger/menu/arrow sync
10. `sync_slider_fill_state` — Slider fill width ← slider value
11. `route_dropdown_scroll` — Mouse wheel on open dropdown

**Background animation:**
- `animate_loading_bar` — Oscillates `LoadingFill` width sinusoidally
- `update_toasts` — Ticks `ToastLifetime`, despawns expired toasts

## Color Theme

Dark base (`15, 14, 23`) with panel variants, neon accent colors, and black outlines. All colors are in `theme` module as functions returning `Color`, so you can override them:

```rust
use bevy_toon_ui::theme;

let panel_bg = theme::bg_panel();       // (26, 26, 46)
let highlight = theme::gold();           // (255, 200, 0)
let hp_color = theme::hp();              // (255, 42, 109)
```

## Widget Reference

### Frame & Layout

| Function | Description |
|---|---|
| `widgets::spawn_ui_frame` | Root camera + background + note row + content grid + toast container + modal overlay. Returns `UiFrame { note, content }`. |
| `widgets::spawn_note_bar` | Colored highlight bar at the top of the page |
| `fn spawn_shadow_box` *(private)* | Inset shadow wrapper (used internally) |
| `fn spawn_titled_panel` *(private)* | Shadow box + title + gloss strip (used internally) |

### Controls

| Function (in `controls` module) | Description |
|---|---|
| `spawn_dropdown` | Scrollable dropdown with trigger, option list, and gold scrollbar |
| `spawn_dropdown_option` | Single option row for a dropdown |
| `spawn_slider` | Horizontal slider with track, fill, and value readout |

### Low-Level Helpers *(private, used by presets)*

- `spawn_button` — Standard clickable button with palette
- `spawn_gloss` — Semi-transparent white overlay strip
- `spawn_resource_bar` — Label + value + colored fill track
- `spawn_currency_token` — Icon box + value text
- `spawn_stat_row` — Label-value pair on a single line
- `spawn_item_slot` — Grid item with rarity border frame
- `spawn_skill_slot` — Skill icon + key badge + optional cooldown mask
- `spawn_quest_item` — Checkbox + title + progress bar
- `spawn_tab_button` — Tab-style button with label

### Demo Presets

These functions hardcode sample data for showcase purposes:

| Function | Shows |
|---|---|
| `widgets::spawn_resource_panel` | HP / MP / ST bars |
| `widgets::spawn_currency_panel` | Gold & gem tokens + add buttons |
| `widgets::spawn_character_card` | Avatar + name + stats |
| `widgets::spawn_inventory_panel` | 5×2 item grid with rarity borders |
| `widgets::spawn_skill_panel` | 4 skill slots with key bindings |
| `widgets::spawn_dialogue_panel` | NPC speech + response buttons |
| `widgets::spawn_quest_panel` | 3 quest items with progress bars |
| `widgets::spawn_tabs_panel` | 3-tab panel (Equipment / Skills / Stats) |
| `widgets::spawn_loading_panel` | Animated loading bar |
| `widgets::spawn_dropdown_panel` | Dropdown with 20 scrollable options |
| `widgets::spawn_actions_panel` | Buttons that open a modal dialog |
