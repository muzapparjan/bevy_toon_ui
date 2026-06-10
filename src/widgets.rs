use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};

use crate::{
    components::{
        ButtonPalette, ClickAction, LoadingFill, ModalOverlay, QuestCheck, QuestMark, TabButton,
        TabLabel, TabPanel, ToastContainer, UiTab,
    },
    controls, theme,
};

pub struct UiFrame {
    pub note: Entity,
    pub content: Entity,
}

pub fn spawn_ui_frame(commands: &mut Commands) -> UiFrame {
    commands.spawn(Camera2d);

    let root = commands
        .spawn((
            Name::new("UiRoot"),
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(24.0)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(theme::bg_base()),
        ))
        .id();

    let mut note = None;
    let mut content = None;

    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                Name::new("UiStage"),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(1320.0),
                    min_height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(24.0),
                    ..default()
                },
            ))
            .with_children(|stage| {
                note = Some(
                    stage
                        .spawn((
                            Name::new("UiNoteRow"),
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                        ))
                        .id(),
                );
                content = Some(
                    stage
                        .spawn((
                            Name::new("UiGrid"),
                            Node {
                                width: Val::Percent(100.0),
                                flex_wrap: FlexWrap::Wrap,
                                row_gap: Val::Px(theme::GRID_GAP),
                                column_gap: Val::Px(theme::GRID_GAP),
                                align_items: AlignItems::FlexStart,
                                ..default()
                            },
                        ))
                        .id(),
                );
            });

        parent.spawn((
            Name::new("ToastContainer"),
            ToastContainer,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                right: Val::Px(20.0),
                width: Val::Px(270.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                align_items: AlignItems::FlexEnd,
                ..default()
            },
        ));

        parent
            .spawn((
                Name::new("ModalOverlay"),
                Button,
                ModalOverlay,
                ClickAction::CloseModal,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    left: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(24.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(theme::overlay_scrim()),
            ))
            .with_children(spawn_modal_box);
    });

    UiFrame {
        note: note.expect("note row should be created"),
        content: content.expect("content grid should be created"),
    }
}

pub fn spawn_dropdown_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Dropdown", theme::PANEL_WIDTH, 240.0, |panel| {
        controls::spawn_dropdown(
            panel,
            220.0,
            "Pick an option...",
            theme::body_font(16.0),
            (),
            |menu, dropdown| {
                for i in 1..=20 {
                    let label = format!("Option {} — long description", i);
                    let toast = format!("Selected option {}", i);
                    controls::spawn_dropdown_option(
                        menu,
                        dropdown,
                        &label,
                        theme::body_font(16.0),
                        ClickAction::Toast(Box::leak(toast.into_boxed_str())),
                        (),
                    );
                }
            },
        );
        panel.spawn((
            Text::new("20 options — scroll test with gold thumb."),
            theme::body_font(13.0),
            TextColor(theme::text_muted()),
        ));
    });
}

pub fn spawn_note_bar(parent: &mut ChildSpawnerCommands, text: &str) {
    spawn_shadow_box(parent, 1180.0, 58.0, |shadow| {
        shadow
            .spawn((
                Node {
                    width: Val::Px(1180.0),
                    min_height: Val::Px(52.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::rarity_epic()),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new(text),
                    theme::body_font(13.0),
                    TextColor(theme::rarity_epic()),
                ));
            });
    });
}

pub fn spawn_resource_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Resources", theme::PANEL_WIDTH, 220.0, |panel| {
        spawn_resource_bar(panel, "HP", "750 / 1000", 75.0, theme::hp());
        spawn_resource_bar(panel, "MP", "120 / 200", 60.0, theme::mp());
        spawn_resource_bar(panel, "ST", "45 / 100", 45.0, theme::stamina());
    });
}

pub fn spawn_currency_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Currency", theme::PANEL_WIDTH, 176.0, |panel| {
        panel
            .spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(20.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                spawn_currency_token(row, "$", "9,999", theme::gold(), theme::outline());
                spawn_currency_token(row, "*", "328", theme::diamond(), theme::diamond());
            });

        panel
            .spawn(Node {
                width: Val::Percent(100.0),
                margin: UiRect::top(Val::Px(8.0)),
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|row| {
                spawn_button(
                    row,
                    "+ Gold",
                    ButtonPalette::new(
                        theme::hp(),
                        theme::hp_hover(),
                        theme::hp_pressed(),
                        theme::white(),
                    ),
                    ClickAction::Toast("Gold +100"),
                    126.0,
                );
                spawn_button(
                    row,
                    "+ Gems",
                    ButtonPalette::new(
                        theme::mp(),
                        theme::mp_hover(),
                        theme::mp_pressed(),
                        theme::bg_base(),
                    ),
                    ClickAction::Toast("Gems +5"),
                    126.0,
                );
            });
    });
}

pub fn spawn_character_card(parent: &mut ChildSpawnerCommands) {
    spawn_shadow_box(parent, 260.0, 238.0, |shadow| {
        shadow
            .spawn((
                Node {
                    width: Val::Px(260.0),
                    min_height: Val::Px(232.0),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|card| {
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        border: UiRect::bottom(Val::Px(theme::OUTLINE_WIDTH)),
                        column_gap: Val::Px(12.0),
                        align_items: AlignItems::Center,
                        position_type: PositionType::Relative,
                        ..default()
                    },
                    BackgroundColor(theme::hp()),
                    BorderColor::all(theme::outline()),
                ))
                .with_children(|header| {
                    spawn_gloss(header, 16.0, 0.22);
                    header
                        .spawn((
                            Node {
                                width: Val::Px(48.0),
                                height: Val::Px(48.0),
                                border: UiRect::all(Val::Px(3.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(theme::bg_base()),
                            BorderColor::all(theme::outline()),
                        ))
                        .with_children(|avatar| {
                            avatar.spawn((
                                Text::new("@"),
                                theme::title_font(28.0),
                                TextColor(theme::white()),
                            ));
                        });
                    header.spawn((
                        Text::new("CHARACTER"),
                        theme::title_font(18.0),
                        TextColor(theme::white()),
                    ));
                });

                card.spawn(Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|body| {
                    spawn_resource_bar(body, "HP", "80%", 80.0, theme::hp());
                    spawn_stat_row(body, "STR", "24");
                    spawn_stat_row(body, "DEX", "18");
                    spawn_stat_row(body, "INT", "12");
                });
            });
    });
}

pub fn spawn_inventory_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Inventory", theme::PANEL_WIDTH, 214.0, |panel| {
        panel
            .spawn(Node {
                width: Val::Percent(100.0),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::px(5, 56.0),
                row_gap: Val::Px(10.0),
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|grid| {
                spawn_item_slot(grid, "S", Some(theme::rarity_common()), false);
                spawn_item_slot(grid, "D", Some(theme::rarity_rare()), false);
                spawn_item_slot(grid, "B", Some(theme::rarity_epic()), false);
                spawn_item_slot(grid, "A", Some(theme::rarity_legend()), false);
                spawn_item_slot(grid, "C", Some(theme::rarity_myth()), false);
                spawn_item_slot(grid, "F", Some(theme::rarity_rare()), false);
                spawn_item_slot(grid, "R", Some(theme::rarity_epic()), false);
                spawn_item_slot(grid, "X", Some(theme::rarity_common()), false);
                spawn_item_slot(grid, "L", None, true);
                spawn_item_slot(grid, "L", None, true);
            });
    });
}

pub fn spawn_skill_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Skill Slots", theme::PANEL_WIDTH, 164.0, |panel| {
        panel
            .spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|row| {
                spawn_skill_slot(row, "F", "Q", None);
                spawn_skill_slot(row, "L", "W", Some("3.2"));
                spawn_skill_slot(row, "I", "E", Some("12"));
                spawn_skill_slot(row, "U", "R", None);
            });
    });
}

pub fn spawn_dialogue_panel(parent: &mut ChildSpawnerCommands) {
    spawn_shadow_box(parent, 486.0, 274.0, |shadow| {
        shadow
            .spawn((
                Node {
                    width: Val::Px(480.0),
                    min_height: Val::Px(256.0),
                    padding: UiRect::all(Val::Px(18.0)),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    position_type: PositionType::Relative,
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|dialog| {
                dialog.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(30.0),
                        bottom: Val::Px(-16.0),
                        width: Val::Px(24.0),
                        height: Val::Px(24.0),
                        border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                        ..default()
                    },
                    BackgroundColor(theme::bg_panel()),
                    BorderColor::all(theme::outline()),
                ));
                dialog.spawn((
                    Text::new(
                        "You finally made it. If you want out, you will have to survive my trial first.",
                    ),
                    theme::body_font(16.0),
                    TextColor(theme::white()),
                ));
                dialog
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::left(Val::Px(12.0)),
                            border: UiRect::left(Val::Px(3.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(8.0),
                            ..default()
                        },
                        BorderColor::all(theme::hp()),
                    ))
                    .with_children(|options| {
                        spawn_button(
                            options,
                            "Accept Trial",
                            ButtonPalette::new(
                                theme::bg_base(),
                                theme::bg_panel_light_hover(),
                                theme::bg_panel_light(),
                                theme::white(),
                            ),
                            ClickAction::Toast("Accepted challenge"),
                            420.0,
                        );
                        spawn_button(
                            options,
                            "Ask For A Discount",
                            ButtonPalette::new(
                                theme::bg_base(),
                                theme::bg_panel_light_hover(),
                                theme::bg_panel_light(),
                                theme::white(),
                            ),
                            ClickAction::Toast("Tried bargaining"),
                            420.0,
                        );
                        spawn_button(
                            options,
                            "Leave",
                            ButtonPalette::new(
                                theme::bg_base(),
                                theme::bg_panel_light_hover(),
                                theme::bg_panel_light(),
                                theme::white(),
                            ),
                            ClickAction::Toast("Left the encounter"),
                            420.0,
                        );
                    });
            });
    });
}

pub fn spawn_quest_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Quest Log", theme::PANEL_WIDTH, 236.0, |panel| {
        panel
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|list| {
                spawn_quest_item(list, "Defeat the first warden", 100.0, true);
                spawn_quest_item(list, "Collect 5 chaos shards", 60.0, false);
                spawn_quest_item(list, "Clear the floor unharmed", 0.0, false);
            });
    });
}

pub fn spawn_tabs_panel(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Name::new("TabsPanel"),
            Node {
                width: Val::Px(360.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(0.0),
                ..default()
            },
        ))
        .with_children(|tabs| {
            tabs.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|header| {
                spawn_tab_button(header, UiTab::Equipment, true);
                spawn_tab_button(header, UiTab::Skills, false);
                spawn_tab_button(header, UiTab::Stats, false);
            });

            spawn_shadow_box(tabs, 360.0, 208.0, |shadow| {
                shadow
                    .spawn((
                        Node {
                            width: Val::Px(360.0),
                            min_height: Val::Px(202.0),
                            padding: UiRect::all(Val::Px(16.0)),
                            border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        BackgroundColor(theme::bg_panel_light()),
                        BorderColor::all(theme::outline()),
                    ))
                    .with_children(|body| {
                        body.spawn((
                            TabPanel(UiTab::Equipment),
                            Node {
                                width: Val::Percent(100.0),
                                display: Display::Grid,
                                grid_template_columns: RepeatedGridTrack::px(3, 56.0),
                                row_gap: Val::Px(10.0),
                                column_gap: Val::Px(10.0),
                                ..default()
                            },
                        ))
                        .with_children(|grid| {
                            spawn_item_slot(grid, "S", Some(theme::rarity_legend()), false);
                            spawn_item_slot(grid, "D", Some(theme::rarity_epic()), false);
                            spawn_item_slot(grid, "B", Some(theme::rarity_rare()), false);
                        });

                        body.spawn((
                            TabPanel(UiTab::Skills),
                            Node {
                                width: Val::Percent(100.0),
                                display: Display::None,
                                column_gap: Val::Px(12.0),
                                ..default()
                            },
                        ))
                        .with_children(|skills| {
                            spawn_skill_slot(skills, "F", "Q", None);
                            spawn_skill_slot(skills, "L", "W", Some("5"));
                            spawn_skill_slot(skills, "I", "E", None);
                        });

                        body.spawn((
                            TabPanel(UiTab::Stats),
                            Node {
                                width: Val::Percent(100.0),
                                display: Display::None,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                ..default()
                            },
                        ))
                        .with_children(|stats| {
                            spawn_stat_row(stats, "Strength", "24");
                            spawn_stat_row(stats, "Agility", "18");
                            spawn_stat_row(stats, "Intellect", "12");
                        });
                    });
            });
        });
}

pub fn spawn_loading_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Loading", theme::PANEL_WIDTH, 142.0, |panel| {
        panel
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(18.0),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    ..default()
                },
                BackgroundColor(theme::bg_base()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|track| {
                track
                    .spawn((
                        LoadingFill,
                        Node {
                            width: Val::Percent(35.0),
                            height: Val::Percent(100.0),
                            position_type: PositionType::Relative,
                            ..default()
                        },
                        BackgroundColor(theme::mp()),
                    ))
                    .with_children(|fill| {
                        spawn_gloss(fill, 7.0, 0.26);
                    });
            });
        panel.spawn((
            Text::new("LOADING..."),
            theme::mono_font(18.0),
            TextColor(theme::white()),
        ));
    });
}

pub fn spawn_actions_panel(parent: &mut ChildSpawnerCommands) {
    spawn_titled_panel(parent, "Modal", theme::PANEL_WIDTH, 126.0, |panel| {
        panel
            .spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|row| {
                spawn_button(
                    row,
                    "Open Settings",
                    ButtonPalette::new(
                        theme::hp(),
                        theme::hp_hover(),
                        theme::hp_pressed(),
                        theme::white(),
                    ),
                    ClickAction::OpenModal,
                    146.0,
                );
                spawn_button(
                    row,
                    "Open Shop",
                    ButtonPalette::new(
                        theme::bg_panel_light(),
                        theme::bg_panel_light_hover(),
                        theme::bg_panel_light(),
                        theme::white(),
                    ),
                    ClickAction::OpenModal,
                    126.0,
                );
            });
    });
}

fn spawn_modal_box(parent: &mut ChildSpawnerCommands) {
    spawn_shadow_box(parent, 420.0, 286.0, |shadow| {
        shadow
            .spawn((
                Node {
                    width: Val::Px(420.0),
                    min_height: Val::Px(280.0),
                    padding: UiRect::all(Val::Px(24.0)),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(16.0),
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|modal| {
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|header| {
                        header.spawn((
                            Text::new("Settings"),
                            theme::title_font(22.0),
                            TextColor(theme::gold()),
                        ));
                        spawn_button(
                            header,
                            "X",
                            ButtonPalette::new(theme::bg_panel_light(), theme::bg_panel_light_hover(), theme::bg_panel_light(), theme::hp()),
                            ClickAction::CloseModal,
                            42.0,
                        );
                    });
                modal.spawn((
                    Text::new(
                        "Pure-color, hard-edge UI pieces that can be mirrored in Godot with flat styleboxes and overlay strips.",
                    ),
                    theme::body_font(15.0),
                    TextColor(theme::white()),
                ));
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        margin: UiRect::top(Val::Px(10.0)),
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|actions| {
                        spawn_button(
                            actions,
                            "Cancel",
                            ButtonPalette::new(
                                theme::bg_panel_light(),
                                theme::bg_panel_light_hover(),
                                theme::bg_panel_light(),
                                theme::white(),
                            ),
                            ClickAction::CloseModal,
                            98.0,
                        );
                        spawn_button(
                            actions,
                            "Save",
                            ButtonPalette::new(theme::hp(), theme::hp_hover(), theme::hp_pressed(), theme::white()),
                            ClickAction::SaveModal,
                            98.0,
                        );
                    });
            });
    });
}

fn spawn_titled_panel(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    width: f32,
    min_height: f32,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    spawn_shadow_box(parent, width, min_height, |shadow| {
        shadow
            .spawn((
                Node {
                    width: Val::Px(width),
                    min_height: Val::Px(min_height),
                    padding: UiRect::all(Val::Px(theme::PANEL_PADDING)),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    position_type: PositionType::Relative,
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|panel| {
                spawn_gloss(panel, 18.0, 0.18);
                panel.spawn((
                    Text::new(title),
                    theme::title_font(22.0),
                    TextColor(theme::gold()),
                ));
                build(panel);
            });
    });
}

fn spawn_shadow_box(
    parent: &mut ChildSpawnerCommands,
    width: f32,
    min_height: f32,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                width: Val::Px(width + theme::SHADOW_OFFSET),
                min_height: Val::Px(min_height + theme::SHADOW_OFFSET),
                padding: UiRect::new(
                    Val::Px(0.0),
                    Val::Px(theme::SHADOW_OFFSET),
                    Val::Px(0.0),
                    Val::Px(theme::SHADOW_OFFSET),
                ),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(theme::outline()),
        ))
        .with_children(build);
}

fn spawn_gloss(parent: &mut ChildSpawnerCommands, height: f32, alpha: f32) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            height: Val::Px(height),
            ..default()
        },
        BackgroundColor(theme::gloss(alpha)),
    ));
}

fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    palette: ButtonPalette,
    action: ClickAction,
    min_width: f32,
) {
    parent
        .spawn((
            Button,
            action,
            palette,
            Node {
                min_width: Val::Px(min_width),
                padding: UiRect::new(Val::Px(12.0), Val::Px(12.0), Val::Px(8.0), Val::Px(8.0)),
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
                Text::new(label),
                theme::body_font(16.0),
                TextColor(palette.text),
                TextLayout::new_with_justify(Justify::Center),
            ));
        });
}

fn spawn_resource_bar(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    value: &str,
    fill: f32,
    color: Color,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|bar| {
            bar.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|labels| {
                labels.spawn((
                    Text::new(label),
                    theme::mono_font(20.0),
                    TextColor(theme::white()),
                ));
                labels.spawn((
                    Text::new(value),
                    theme::mono_font(20.0),
                    TextColor(theme::white()),
                ));
            });

            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(22.0),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    ..default()
                },
                BackgroundColor(theme::bg_base()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|track| {
                track
                    .spawn((
                        Node {
                            width: Val::Percent(fill),
                            height: Val::Percent(100.0),
                            position_type: PositionType::Relative,
                            ..default()
                        },
                        BackgroundColor(color),
                    ))
                    .with_children(|fill_node| {
                        spawn_gloss(fill_node, 8.0, 0.24);
                        fill_node.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                right: Val::Px(0.0),
                                bottom: Val::Px(0.0),
                                height: Val::Px(8.0),
                                ..default()
                            },
                            BackgroundColor(theme::shade(0.22)),
                        ));
                    });
            });
        });
}

fn spawn_currency_token(
    parent: &mut ChildSpawnerCommands,
    symbol: &str,
    value: &str,
    icon_color: Color,
    text_color: Color,
) {
    parent
        .spawn(Node {
            column_gap: Val::Px(8.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|token| {
            token
                .spawn((
                    Node {
                        width: Val::Px(24.0),
                        height: Val::Px(24.0),
                        border: UiRect::all(Val::Px(3.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(icon_color),
                    BorderColor::all(theme::outline()),
                ))
                .with_children(|icon| {
                    icon.spawn((
                        Text::new(symbol),
                        theme::body_font(14.0),
                        TextColor(theme::outline()),
                    ));
                });
            token.spawn((
                Text::new(value),
                theme::mono_font(26.0),
                TextColor(text_color),
            ));
        });
}

fn spawn_stat_row(parent: &mut ChildSpawnerCommands, label: &str, value: &str) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                theme::mono_font(18.0),
                TextColor(theme::white()),
            ));
            row.spawn((
                Text::new(value),
                theme::mono_font(18.0),
                TextColor(theme::white()),
            ));
        });
}

fn spawn_item_slot(
    parent: &mut ChildSpawnerCommands,
    icon: &str,
    rarity: Option<Color>,
    locked: bool,
) {
    spawn_shadow_box(parent, 56.0, 56.0, |shadow| {
        shadow
            .spawn((
                Node {
                    width: Val::Px(56.0),
                    height: Val::Px(56.0),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    position_type: PositionType::Relative,
                    ..default()
                },
                BackgroundColor(if locked {
                    theme::bg_panel()
                } else {
                    theme::bg_base()
                }),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|slot| {
                if let Some(color) = rarity {
                    slot.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(-5.0),
                            top: Val::Px(-5.0),
                            width: Val::Px(66.0),
                            height: Val::Px(66.0),
                            border: UiRect::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(theme::transparent()),
                        BorderColor::all(color),
                    ));
                }
                slot.spawn((
                    Text::new(icon),
                    theme::title_font(24.0),
                    TextColor(if locked {
                        theme::text_muted()
                    } else {
                        theme::white()
                    }),
                ));
            });
    });
}

fn spawn_skill_slot(
    parent: &mut ChildSpawnerCommands,
    icon: &str,
    key: &str,
    cooldown: Option<&str>,
) {
    spawn_shadow_box(parent, 64.0, 64.0, |shadow| {
        shadow
            .spawn((
                Node {
                    width: Val::Px(64.0),
                    height: Val::Px(64.0),
                    border: UiRect::all(Val::Px(theme::OUTLINE_WIDTH)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    position_type: PositionType::Relative,
                    ..default()
                },
                BackgroundColor(theme::bg_panel()),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|slot| {
                slot.spawn((
                    Text::new(icon),
                    theme::title_font(28.0),
                    TextColor(theme::white()),
                ));
                slot.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(-4.0),
                        bottom: Val::Px(-4.0),
                        width: Val::Px(22.0),
                        height: Val::Px(22.0),
                        border: UiRect::all(Val::Px(2.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(theme::outline()),
                    BorderColor::all(theme::white()),
                ))
                .with_children(|key_badge| {
                    key_badge.spawn((
                        Text::new(key),
                        theme::mono_font(16.0),
                        TextColor(theme::white()),
                    ));
                });

                if let Some(cooldown_text) = cooldown {
                    slot.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(0.0),
                            left: Val::Px(0.0),
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(theme::shade(0.65)),
                    ))
                    .with_children(|mask| {
                        mask.spawn((
                            Text::new(cooldown_text),
                            theme::mono_font(22.0),
                            TextColor(theme::white()),
                        ));
                    });
                }
            });
    });
}

fn spawn_quest_item(parent: &mut ChildSpawnerCommands, title: &str, progress: f32, checked: bool) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(2.0)),
                column_gap: Val::Px(10.0),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(theme::bg_base()),
            BorderColor::all(theme::outline()),
        ))
        .with_children(|item| {
            let palette = if checked {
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

            item.spawn((
                Button,
                ClickAction::ToggleQuest,
                QuestCheck { checked },
                palette,
                Node {
                    width: Val::Px(20.0),
                    height: Val::Px(20.0),
                    border: UiRect::all(Val::Px(2.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette.normal),
                BorderColor::all(theme::outline()),
            ))
            .with_children(|check| {
                check.spawn((
                    QuestMark,
                    Text::new(if checked { "X" } else { "" }),
                    theme::body_font(12.0),
                    TextColor(theme::outline()),
                ));
            });

            item.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|info| {
                info.spawn((
                    Text::new(title),
                    theme::body_font(15.0),
                    TextColor(theme::white()),
                ));
                info.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(theme::bg_panel()),
                    BorderColor::all(theme::outline()),
                ))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: Val::Percent(progress),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(theme::gold()),
                    ));
                });
            });
        });
}

fn spawn_tab_button(parent: &mut ChildSpawnerCommands, tab: UiTab, active: bool) {
    let palette = if active {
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

    parent
        .spawn((
            Button,
            ClickAction::SelectTab(tab),
            TabButton(tab),
            palette,
            Node {
                padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(8.0), Val::Px(8.0)),
                border: UiRect::new(
                    Val::Px(theme::OUTLINE_WIDTH),
                    Val::Px(theme::OUTLINE_WIDTH),
                    Val::Px(theme::OUTLINE_WIDTH),
                    Val::Px(0.0),
                ),
                ..default()
            },
            BackgroundColor(palette.normal),
            BorderColor::all(theme::outline()),
        ))
        .with_children(|button| {
            button.spawn((
                TabLabel(tab),
                Text::new(tab.label()),
                theme::body_font(16.0),
                TextColor(palette.text),
            ));
        });
}
