// Bevy query types are unavoidably complex.
#![allow(clippy::type_complexity)]

mod components;
pub mod controls;
mod interactions;
pub mod theme;
pub mod widgets;

use bevy::prelude::*;
use bevy_ui_widgets::ScrollbarPlugin;

pub use components::{ButtonPalette, ClickAction, UiState, UiTab};

pub struct ToonUiPlugin;

impl Plugin for ToonUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiState>()
            .init_resource::<controls::UiControlState>()
            .add_message::<controls::UiSliderValueChanged>()
            .add_message::<controls::UiSliderDragFinished>()
            .add_plugins(ScrollbarPlugin)
            .add_systems(
                Update,
                (
                    interactions::update_button_palette,
                    interactions::handle_click_actions,
                    controls::handle_dropdown_trigger_clicks,
                    controls::close_dropdown_on_option_click,
                    controls::handle_slider_inputs,
                    interactions::sync_simple_dropdown_state,
                    interactions::sync_tab_state,
                    interactions::sync_modal_state,
                    controls::sync_dropdown_state,
                    controls::sync_slider_fill_state,
                    controls::route_dropdown_scroll,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    interactions::animate_loading_bar,
                    interactions::update_toasts,
                ),
            );
    }
}
