use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum UiTab {
    #[default]
    Equipment,
    Skills,
    Stats,
}

impl UiTab {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Equipment => "Equipment",
            Self::Skills => "Skills",
            Self::Stats => "Stats",
        }
    }
}

#[derive(Resource, Clone, Copy)]
pub struct UiState {
    pub active_tab: UiTab,
    pub dropdown_open: bool,
    pub modal_open: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            active_tab: UiTab::Equipment,
            dropdown_open: false,
            modal_open: false,
        }
    }
}

#[derive(Component, Clone, Copy)]
pub struct ButtonPalette {
    pub normal: Color,
    pub hovered: Color,
    pub pressed: Color,
    pub text: Color,
}

impl ButtonPalette {
    pub fn new(normal: Color, hovered: Color, pressed: Color, text: Color) -> Self {
        Self {
            normal,
            hovered,
            pressed,
            text,
        }
    }
}

#[derive(Component, Clone, Copy)]
pub enum ClickAction {
    Toast(&'static str),
    QuitApp,
    ToggleDropdown,
    SelectTab(UiTab),
    OpenModal,
    CloseModal,
    SaveModal,
    ToggleQuest,
}

#[derive(Component)]
pub struct LoadingFill;

#[derive(Component)]
pub struct ToastContainer;

#[derive(Component)]
pub struct ToastLifetime(pub Timer);

#[derive(Component)]
pub struct DropdownTrigger;

#[derive(Component)]
pub struct DropdownMenu;

#[derive(Component)]
pub struct DropdownValueText;

#[derive(Component)]
pub struct DropdownArrow;

#[derive(Component, Clone, Copy)]
pub struct TabButton(pub UiTab);

#[derive(Component, Clone, Copy)]
pub struct TabLabel(pub UiTab);

#[derive(Component, Clone, Copy)]
pub struct TabPanel(pub UiTab);

#[derive(Component)]
pub struct ModalOverlay;

#[derive(Component)]
pub struct QuestCheck {
    pub checked: bool,
}

#[derive(Component)]
pub struct QuestMark;
