use bevy::{
    ecs::hierarchy::ChildSpawnerCommands,
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    ui::{
        ComputedNode, ComputedUiRenderTargetInfo, FocusPolicy, GlobalZIndex, UiGlobalTransform,
        UiScale,
    },
    window::PrimaryWindow,
};
use bevy_ui_widgets::{ControlOrientation, CoreScrollbarThumb, Scrollbar};

use crate::{components::ButtonPalette, theme};

const DROPDOWN_MENU_MAX_HEIGHT: f32 = 188.0;
const DROPDOWN_SCROLLBAR_WIDTH: f32 = 10.0;
const DROPDOWN_SCROLLBAR_MIN_THUMB: f32 = 18.0;
const SCROLL_STEP_PIXELS: f32 = 36.0;

#[derive(Resource, Default)]
pub struct UiControlState {
    pub open_dropdown: Option<Entity>,
    pub active_slider: Option<Entity>,
    pub active_slider_dirty: bool,
    pub wheel_captured: bool,
}

#[derive(Component, Clone, Copy)]
pub struct UiDropdownTrigger(pub Entity);

#[derive(Component, Clone, Copy)]
pub struct UiDropdownMenu(pub Entity);

#[derive(Component, Clone, Copy)]
pub struct UiDropdownArrow(pub Entity);

#[derive(Component, Clone, Copy)]
pub struct UiDropdownOption(pub Entity);

#[derive(Component, Clone, Copy)]
pub struct UiDropdownScrollArea(pub Entity);

#[derive(Component)]
pub struct UiSlider;

#[derive(Component, Clone, Copy)]
pub struct UiSliderFill(pub Entity);

#[derive(Component, Clone, Copy, Deref, DerefMut)]
pub struct UiSliderValue(pub f32);

#[derive(Message, Clone, Copy)]
pub struct UiSliderValueChanged {
    pub slider: Entity,
    pub value: f32,
}

#[derive(Message, Clone, Copy)]
pub struct UiSliderDragFinished {
    pub slider: Entity,
    pub value: f32,
}

pub fn spawn_dropdown<ValueTextExtra: Bundle>(
    parent: &mut ChildSpawnerCommands,
    width: f32,
    value_text: impl Into<String>,
    value_font: TextFont,
    value_text_extra: ValueTextExtra,
    build_options: impl FnOnce(&mut ChildSpawnerCommands, Entity),
) {
    let palette = control_palette();
    let mut dropdown = parent.spawn((Node {
        width: Val::Px(width),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        overflow: Overflow::visible(),
        ..default()
    },));
    let dropdown_entity = dropdown.id();

    dropdown.with_children(|dropdown_parent| {
        dropdown_parent
            .spawn((
                Button,
                UiDropdownTrigger(dropdown_entity),
                palette,
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::new(
                        Val::Px(18.0),
                        Val::Px(18.0),
                        Val::Px(12.0),
                        Val::Px(12.0),
                    ),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette.normal),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|trigger| {
                trigger.spawn((
                    Text::new(value_text.into()),
                    value_font.clone(),
                    TextColor(palette.text),
                    value_text_extra,
                ));
                trigger.spawn((
                    Text::new("v"),
                    value_font,
                    TextColor(palette.text),
                    UiDropdownArrow(dropdown_entity),
                ));
            });

        dropdown_parent
            .spawn((
                UiDropdownMenu(dropdown_entity),
                GlobalZIndex(32),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Percent(100.0),
                    width: Val::Percent(100.0),
                    margin: UiRect::top(Val::Px(8.0)),
                    padding: UiRect::all(Val::Px(6.0)),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    column_gap: Val::Px(6.0),
                    align_items: AlignItems::Stretch,
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|menu| {
                let scroll_area_id = menu
                    .spawn((
                        UiDropdownScrollArea(dropdown_entity),
                        ScrollPosition::default(),
                        Node {
                            flex_grow: 1.0,
                            min_width: Val::Px(0.0),
                            max_height: Val::Px(DROPDOWN_MENU_MAX_HEIGHT),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(6.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .with_children(|options| build_options(options, dropdown_entity))
                    .id();

                menu.spawn((
                    Node {
                        width: Val::Px(DROPDOWN_SCROLLBAR_WIDTH),
                        border: UiRect::all(Val::Px(3.0)),
                        flex_shrink: 0.0,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(theme::bg_panel_light()),
                    BorderColor::all(theme::outline()),
                ))
                .with_children(|scrollbar_frame| {
                    scrollbar_frame
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            Scrollbar {
                                orientation: ControlOrientation::Vertical,
                                target: scroll_area_id,
                                min_thumb_length: DROPDOWN_SCROLLBAR_MIN_THUMB,
                            },
                        ))
                        .with_children(|scrollbar| {
                            scrollbar.spawn((
                                CoreScrollbarThumb,
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(theme::gold()),
                            ));
                        });
                });
            });
    });
}

pub fn spawn_dropdown_option<ButtonExtra: Bundle, TextExtra: Bundle>(
    parent: &mut ChildSpawnerCommands,
    dropdown: Entity,
    label: impl Into<String>,
    font: TextFont,
    button_extra: ButtonExtra,
    text_extra: TextExtra,
) {
    let palette = control_palette();

    parent
        .spawn((
            Button,
            UiDropdownOption(dropdown),
            button_extra,
            palette,
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(10.0), Val::Px(10.0)),
                border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette.normal),
            BorderColor::all(theme::outline()),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label.into()),
                font,
                TextColor(palette.text),
                TextLayout::new_with_justify(Justify::Center),
                text_extra,
            ));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_slider<TrackExtra: Bundle, ValueTextExtra: Bundle>(
    parent: &mut ChildSpawnerCommands,
    control_width: f32,
    track_width: f32,
    track_height: f32,
    value_width: f32,
    value_font: TextFont,
    initial_value: f32,
    track_extra: TrackExtra,
    value_text_extra: ValueTextExtra,
) {
    parent
        .spawn((Node {
            width: Val::Px(control_width),
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            ..default()
        },))
        .with_children(|slider| {
            let mut track = slider.spawn((
                Button,
                UiSlider,
                track_extra,
                UiSliderValue(initial_value.clamp(0.0, 1.0)),
                control_palette(),
                Node {
                    width: Val::Px(track_width),
                    height: Val::Px(track_height),
                    padding: UiRect::all(Val::Px(0.0)),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    justify_content: JustifyContent::FlexStart,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(theme::bg_panel_light()),
                BorderColor::all(theme::outline()),
            ));
            let track_entity = track.id();

            track.with_children(|track| {
                track.spawn((
                    UiSliderFill(track_entity),
                    FocusPolicy::Pass,
                    Node {
                        width: Val::Percent(0.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(theme::gold()),
                ));
            });

            slider
                .spawn((
                    Node {
                        width: Val::Px(value_width),
                        padding: UiRect::new(
                            Val::Px(14.0),
                            Val::Px(14.0),
                            Val::Px(10.0),
                            Val::Px(10.0),
                        ),
                        border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(theme::bg_panel_light()),
                    BorderColor::all(theme::outline()),
                ))
                .with_children(|value| {
                    value.spawn((
                        Text::new(""),
                        value_font,
                        TextColor(theme::white()),
                        TextLayout::new_with_justify(Justify::Center),
                        value_text_extra,
                    ));
                });
        });
}

pub fn handle_dropdown_trigger_clicks(
    mut controls: ResMut<UiControlState>,
    triggers: Query<(&Interaction, &UiDropdownTrigger), (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, trigger) in &triggers {
        if *interaction != Interaction::Pressed {
            continue;
        }

        controls.open_dropdown = if controls.open_dropdown == Some(trigger.0) {
            None
        } else {
            Some(trigger.0)
        };
    }
}

pub fn close_dropdown_on_option_click(
    mut controls: ResMut<UiControlState>,
    options: Query<(&Interaction, &UiDropdownOption), (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, option) in &options {
        if *interaction == Interaction::Pressed && controls.open_dropdown == Some(option.0) {
            controls.open_dropdown = None;
        }
    }
}

pub fn sync_dropdown_state(
    controls: Res<UiControlState>,
    mut triggers: Query<(&UiDropdownTrigger, &ButtonPalette, &mut BackgroundColor), With<Button>>,
    mut menus: Query<(&UiDropdownMenu, &mut Node)>,
    mut arrows: Query<(&UiDropdownArrow, &mut Text)>,
) {
    if !controls.is_changed() {
        return;
    }

    for (trigger, palette, mut background) in &mut triggers {
        background.0 = if controls.open_dropdown == Some(trigger.0) {
            palette.pressed
        } else {
            palette.normal
        };
    }

    for (menu, mut node) in &mut menus {
        node.display = if controls.open_dropdown == Some(menu.0) {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (arrow, mut text) in &mut arrows {
        text.0 = if controls.open_dropdown == Some(arrow.0) {
            "^".into()
        } else {
            "v".into()
        };
    }
}

pub fn handle_slider_inputs(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut controls: ResMut<UiControlState>,
    mut changed_writer: MessageWriter<UiSliderValueChanged>,
    mut finished_writer: MessageWriter<UiSliderDragFinished>,
    mut slider_queries: ParamSet<(
        Query<(Entity, &Interaction), (Changed<Interaction>, With<Button>, With<UiSlider>)>,
        Query<
            (
                &ComputedNode,
                &ComputedUiRenderTargetInfo,
                &UiGlobalTransform,
                &mut UiSliderValue,
            ),
            With<UiSlider>,
        >,
        Query<&UiSliderValue, With<UiSlider>>,
    )>,
) {
    for (entity, interaction) in &slider_queries.p0() {
        if *interaction == Interaction::Pressed {
            controls.open_dropdown = None;
            controls.active_slider = Some(entity);
            controls.active_slider_dirty = false;
        }
    }

    if !mouse_buttons.pressed(MouseButton::Left) {
        if let Some(slider) = controls.active_slider.take()
            && controls.active_slider_dirty
            && let Ok(value) = slider_queries.p2().get(slider)
        {
            finished_writer.write(UiSliderDragFinished {
                slider,
                value: value.0,
            });
        }
        controls.active_slider_dirty = false;
        return;
    }

    let Some(active_slider) = controls.active_slider else {
        return;
    };

    let Ok(window) = primary_window.single() else {
        return;
    };
    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    let mut sliders = slider_queries.p1();
    let Ok((node, node_target, transform, mut value)) = sliders.get_mut(active_slider) else {
        controls.active_slider = None;
        controls.active_slider_dirty = false;
        return;
    };

    let Some(next_value) = slider_value_from_cursor_position(
        cursor_position,
        node,
        node_target,
        transform,
        ui_scale.0,
    ) else {
        return;
    };

    if (value.0 - next_value).abs() <= f32::EPSILON {
        return;
    }

    value.0 = next_value;
    controls.active_slider_dirty = true;
    changed_writer.write(UiSliderValueChanged {
        slider: active_slider,
        value: next_value,
    });
}

pub fn sync_slider_fill_state(
    slider_values: Query<&UiSliderValue, With<UiSlider>>,
    mut fills: Query<(&UiSliderFill, &mut Node)>,
) {
    for (fill, mut node) in &mut fills {
        if let Ok(value) = slider_values.get(fill.0) {
            node.width = Val::Percent(value.0 * 100.0);
        }
    }
}

pub fn route_dropdown_scroll(
    mut mouse_wheel_events: MessageReader<MouseWheel>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mut controls: ResMut<UiControlState>,
    dropdown_menus: Query<(&UiDropdownMenu, &ComputedNode, &UiGlobalTransform)>,
    mut dropdown_scroll_areas: Query<(&UiDropdownScrollArea, &ComputedNode, &mut ScrollPosition)>,
) {
    controls.wheel_captured = false;

    let mut scroll_delta = 0.0;
    for event in mouse_wheel_events.read() {
        scroll_delta += match event.unit {
            MouseScrollUnit::Line => event.y * SCROLL_STEP_PIXELS,
            MouseScrollUnit::Pixel => event.y,
        };
    }

    if scroll_delta.abs() <= f32::EPSILON {
        return;
    }

    let Some(open_dropdown) = controls.open_dropdown else {
        return;
    };

    let Ok(window) = primary_window.single() else {
        return;
    };
    let Some(cursor_position) = window.physical_cursor_position() else {
        return;
    };

    let hovered_open_menu = dropdown_menus.iter().any(|(menu, node, transform)| {
        menu.0 == open_dropdown && node.contains_point(*transform, cursor_position)
    });

    if !hovered_open_menu {
        return;
    }

    for (scroll_area, computed, mut scroll_position) in &mut dropdown_scroll_areas {
        if scroll_area.0 != open_dropdown {
            continue;
        }

        let max_offset = ((computed.content_size() - computed.size())
            * computed.inverse_scale_factor)
            .y
            .max(0.0);
        scroll_position.y = (scroll_position.y - scroll_delta).clamp(0.0, max_offset);
        controls.wheel_captured = true;
    }
}

fn control_palette() -> ButtonPalette {
    ButtonPalette::new(
        theme::bg_panel_light(),
        theme::bg_panel_light_hover(),
        theme::bg_panel_light(),
        theme::white(),
    )
}

fn slider_value_from_cursor_position(
    cursor_position: Vec2,
    node: &ComputedNode,
    node_target: &ComputedUiRenderTargetInfo,
    transform: &UiGlobalTransform,
    ui_scale: f32,
) -> Option<f32> {
    if node.size().x <= f32::EPSILON {
        return None;
    }

    let local_pos = transform
        .try_inverse()?
        .transform_point2(cursor_position * node_target.scale_factor() / ui_scale);
    let x_from_left = local_pos.x + node.size().x / 2.0;

    Some((x_from_left / node.size().x).clamp(0.0, 1.0))
}
