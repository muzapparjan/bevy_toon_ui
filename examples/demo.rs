//! Demo showcase for all bevy_toon_ui panel widgets.
//!
//! Run with: `cargo run --example demo`

use bevy::prelude::*;
use bevy_toon_ui::ToonUiPlugin;
use bevy_toon_ui::widgets;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ToonUiPlugin)
        .add_systems(Startup, spawn_demo_ui)
        .run();
}

fn spawn_demo_ui(mut commands: Commands) {
    let frame = widgets::spawn_ui_frame(&mut commands);

    commands.entity(frame.note).with_children(|parent| {
        widgets::spawn_note_bar(
            parent,
            "This is a demonstration of all available bevy_toon_ui widgets.",
        );
    });

    commands.entity(frame.content).with_children(|grid| {
        widgets::spawn_resource_panel(grid);
        widgets::spawn_currency_panel(grid);
        widgets::spawn_character_card(grid);
        widgets::spawn_inventory_panel(grid);
        widgets::spawn_skill_panel(grid);
        widgets::spawn_dialogue_panel(grid);
        widgets::spawn_quest_panel(grid);
        widgets::spawn_tabs_panel(grid);
        widgets::spawn_loading_panel(grid);
        widgets::spawn_dropdown_panel(grid);
        widgets::spawn_actions_panel(grid);
    });
}
