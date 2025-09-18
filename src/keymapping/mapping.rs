//! This module defines the key mapping for the application.

use crate::action::AppAction;
use crate::ratatui_handler::state_machine::AppStates;
use ratatui::crossterm::event::{self, KeyEvent};
use std::collections::HashMap;

/// Represents a key mapping.
///
/// This struct associates a key code with an action to be performed.
pub struct KeyMap {
    /// The key code to map.
    pub key: Option<event::KeyCode>,
    /// The action to perform when the key is pressed.
    pub action: AppAction,
}

/// Initializes the key mappings for different application states.
///
/// This function creates a `HashMap` where keys are `AppStates` and values are
/// vectors of `KeyMap` structs, defining state-specific key bindings.
pub fn init() -> HashMap<AppStates, Vec<KeyMap>> {
    let mut key_maps = HashMap::new();

    // MainMenu key mappings
    key_maps.insert(
        AppStates::MainMenu,
        vec![
            KeyMap {
                key: Some(event::KeyCode::Esc),
                action: AppAction::Quit,
            },
            KeyMap {
                key: Some(event::KeyCode::Char('j')),
                action: AppAction::NoOp, // Handled in main.rs for list navigation
            },
            KeyMap {
                key: Some(event::KeyCode::Char('k')),
                action: AppAction::NoOp, // Handled in main.rs for list navigation
            },
            KeyMap {
                key: Some(event::KeyCode::Enter),
                action: AppAction::Select, // Handled in main.rs for menu item selection
            },
        ],
    );

    // ConfigMenu key mappings
    key_maps.insert(
        AppStates::ConfigMenu,
        vec![
            KeyMap {
                key: Some(event::KeyCode::Esc),
                action: AppAction::SwitchState(AppStates::MainMenu),
            },
            KeyMap {
                key: Some(event::KeyCode::Char('j')),
                action: AppAction::NoOp, // Handled in main.rs for list navigation
            },
            KeyMap {
                key: Some(event::KeyCode::Char('k')),
                action: AppAction::NoOp, // Handled in main.rs for list navigation
            },
            KeyMap {
                key: Some(event::KeyCode::Enter),
                action: AppAction::NoOp, // Handled in main.rs for editing field
            },
        ],
    );

    key_maps
}

/// Evaluates a key event for a specific application state and returns the corresponding action.
///
/// This function takes a `KeyEvent`, the current `AppStates`, and the `HashMap` of key mappings.
/// It looks up the keymap for the current state and returns the associated action.
pub fn eval_event(
    key_event: KeyEvent,
    current_state: AppStates,
    key_mapping: &HashMap<AppStates, Vec<KeyMap>>,
) -> AppAction {
    if let Some(state_key_maps) = key_mapping.get(&current_state) {
        if let Some(key_map) = state_key_maps
            .iter()
            .find(|x| x.key == Some(key_event.code))
        {
            key_map.action.clone()
        } else {
            AppAction::NoOp
        }
    } else {
        AppAction::NoOp
    }
}
