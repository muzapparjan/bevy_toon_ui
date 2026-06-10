use bevy::{app::AppExit, prelude::*};

use crate::{
    components::{
        ButtonPalette, ClickAction, DropdownArrow, DropdownMenu, DropdownTrigger,
        DropdownValueText, LoadingFill, ModalOverlay, QuestCheck, QuestMark, TabButton, TabLabel,
        TabPanel, ToastContainer, ToastLifetime, UiState,
    },
    theme,
};

pub fn update_button_palette(
    mut buttons: Query<
        (&Interaction, &ButtonPalette, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (interaction, palette, mut background) in &mut buttons {
        background.0 = match *interaction {
            Interaction::None => palette.normal,
            Interaction::Hovered => palette.hovered,
            Interaction::Pressed => palette.pressed,
        };
    }
}

pub fn handle_click_actions(
    mut commands: Commands,
    mut app_exit: MessageWriter<AppExit>,
    mut state: ResMut<UiState>,
    button_actions: Query<
        (Entity, &Interaction, &ClickAction),
        (Changed<Interaction>, With<Button>),
    >,
    mut quest_checks: Query<(
        &mut QuestCheck,
        &Children,
        &mut ButtonPalette,
        &mut BackgroundColor,
    )>,
    mut quest_marks: Query<&mut Text, With<QuestMark>>,
    toast_containers: Query<Entity, With<ToastContainer>>,
) {
    let toast_container = toast_containers.iter().next();

    for (entity, interaction, action) in &button_actions {
        if *interaction != Interaction::Pressed {
            continue;
        }

        match *action {
            ClickAction::Toast(message) => {
                if let Some(container) = toast_container {
                    spawn_toast(&mut commands, container, message);
                }
            }
            ClickAction::QuitApp => {
                app_exit.write(AppExit::Success);
            }
            ClickAction::ToggleDropdown => {
                state.dropdown_open = !state.dropdown_open;
            }
            ClickAction::SelectTab(tab) => {
                state.active_tab = tab;
            }
            ClickAction::OpenModal => {
                state.modal_open = true;
            }
            ClickAction::CloseModal => {
                state.modal_open = false;
            }
            ClickAction::SaveModal => {
                state.modal_open = false;
                if let Some(container) = toast_container {
                    spawn_toast(&mut commands, container, "Settings saved");
                }
            }
            ClickAction::ToggleQuest => {
                if let Ok((mut quest, children, mut palette, mut background)) =
                    quest_checks.get_mut(entity)
                {
                    quest.checked = !quest.checked;
                    let next_palette = if quest.checked {
                        ButtonPalette::new(
                            theme::green(),
                            theme::green(),
                            theme::green(),
                            theme::outline(),
                        )
                    } else {
                        ButtonPalette::new(
                            theme::bg_panel(),
                            theme::bg_panel_light_hover(),
                            theme::bg_panel_light(),
                            theme::white(),
                        )
                    };
                    *palette = next_palette;
                    background.0 = next_palette.normal;
                    for child in children.iter() {
                        if let Ok(mut text) = quest_marks.get_mut(child) {
                            text.0 = if quest.checked {
                                "X".into()
                            } else {
                                String::new()
                            };
                        }
                    }
                }
            }
        }
    }
}

pub fn sync_tab_state(
    state: Res<UiState>,
    mut tab_buttons: Query<(&TabButton, &mut ButtonPalette, &mut BackgroundColor)>,
    mut tab_labels: Query<(&TabLabel, &mut TextColor)>,
    mut tab_panels: Query<(&TabPanel, &mut Node)>,
) {
    if !state.is_changed() {
        return;
    }

    for (tab_button, mut palette, mut background) in &mut tab_buttons {
        let active = tab_button.0 == state.active_tab;
        *palette = if active {
            ButtonPalette::new(
                theme::bg_panel_light(),
                theme::bg_panel_light_hover(),
                theme::bg_panel_light(),
                theme::gold(),
            )
        } else {
            ButtonPalette::new(
                theme::bg_panel(),
                theme::bg_panel_light_hover(),
                theme::bg_panel_light(),
                theme::white(),
            )
        };
        background.0 = palette.normal;
    }

    for (tab_label, mut color) in &mut tab_labels {
        color.0 = if tab_label.0 == state.active_tab {
            theme::gold()
        } else {
            theme::white()
        };
    }

    for (tab_panel, mut node) in &mut tab_panels {
        node.display = if tab_panel.0 == state.active_tab {
            Display::Flex
        } else {
            Display::None
        };
    }
}

pub fn sync_simple_dropdown_state(
    state: Res<UiState>,
    mut trigger_query: Query<(&mut ButtonPalette, &mut BackgroundColor), With<DropdownTrigger>>,
    mut menu_query: Query<&mut Node, With<DropdownMenu>>,
    mut text_queries: ParamSet<(
        Query<&mut Text, With<DropdownValueText>>,
        Query<&mut Text, With<DropdownArrow>>,
    )>,
) {
    if !state.is_changed() {
        return;
    }

    let trigger_palette = ButtonPalette::new(
        theme::bg_panel_light(),
        theme::bg_panel_light_hover(),
        theme::bg_panel_light(),
        theme::white(),
    );

    for (mut palette, mut background) in &mut trigger_query {
        *palette = trigger_palette;
        background.0 = trigger_palette.normal;
        if state.dropdown_open {
            background.0 = trigger_palette.pressed;
        }
    }

    for mut node in &mut menu_query {
        node.display = if state.dropdown_open {
            Display::Flex
        } else {
            Display::None
        };
    }

    for mut text in &mut text_queries.p1() {
        text.0 = if state.dropdown_open {
            "^".into()
        } else {
            "v".into()
        };
    }
}

pub fn sync_modal_state(state: Res<UiState>, mut overlays: Query<&mut Node, With<ModalOverlay>>) {
    if !state.is_changed() {
        return;
    }

    for mut node in &mut overlays {
        node.display = if state.modal_open {
            Display::Flex
        } else {
            Display::None
        };
    }
}

pub fn animate_loading_bar(time: Res<Time>, mut fills: Query<&mut Node, With<LoadingFill>>) {
    let progress = ((time.elapsed_secs() * 1.4).sin() * 0.5 + 0.5) * 100.0;
    for mut node in &mut fills {
        node.width = Val::Percent(progress.clamp(6.0, 100.0));
    }
}

pub fn update_toasts(
    mut commands: Commands,
    time: Res<Time>,
    mut toasts: Query<(Entity, &mut ToastLifetime)>,
) {
    for (entity, mut timer) in &mut toasts {
        timer.0.tick(time.delta());
        if timer.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_toast(commands: &mut Commands, container: Entity, message: &str) {
    commands.entity(container).with_children(|parent| {
        parent
            .spawn((
                ToastLifetime(Timer::from_seconds(2.8, TimerMode::Once)),
                Node {
                    width: Val::Px(250.0),
                    min_height: Val::Px(52.0),
                    padding: UiRect::new(
                        Val::Px(14.0),
                        Val::Px(14.0),
                        Val::Px(10.0),
                        Val::Px(10.0),
                    ),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    column_gap: Val::Px(10.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|toast| {
                toast.spawn((
                    Text::new("!"),
                    theme::title_font(20.0),
                    TextColor(theme::gold()),
                ));
                toast.spawn((
                    Text::new(message),
                    theme::body_font(15.0),
                    TextColor(theme::white()),
                ));
            });
    });
}
