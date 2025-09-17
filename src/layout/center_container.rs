//! This module provides a utility function to center a `Rect` within another `Rect`.

use ratatui::layout::{Constraint, Flex, Layout, Rect};

/// Centers a `Rect` within a given `area`.
///
/// This function takes a `Rect` representing the available area,
/// and two `Constraint`s for horizontal and vertical centering.
/// It returns a new `Rect` that is centered within the given `area`.
pub fn center(area: Rect, horizontal: Constraint, vertical: Constraint) -> Rect {
    let [area] = Layout::horizontal([horizontal])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([vertical]).flex(Flex::Center).areas(area);
    area
}
