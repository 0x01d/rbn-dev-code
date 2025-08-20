// src/app/splash.rs - Updated to work with new router
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState},
};
use crate::app::router::View;
use crate::app::tui_helpers::centered_rect;
use crate::app::models::intro::IntroModel;
use ratzilla::event::{KeyCode, KeyEvent, MouseButton};

/// Menu item in the splash screen
#[derive(Debug, Clone)]
struct MenuItem {
    label: &'static str,
    view: View,
}

impl MenuItem {
    const fn new(label: &'static str, view: View) -> Self {
        Self { label, view }
    }
}

/// Splash screen model
pub struct SplashModel {
    intro: IntroModel,
    menu_items: Vec<MenuItem>,
    list_state: ListState,
    mouse_coords: (u16, u16),
    menu_area: Rect,
}

impl SplashModel {
    pub fn new() -> Self {
        // Define menu items
        let menu_items = vec![
            MenuItem::new("Blog", View::Blog),
            MenuItem::new("About", View::About),
        ];
        
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        
        Self {
            intro: IntroModel::new(),
            menu_items,
            list_state,
            mouse_coords: (0, 0),
            menu_area: Rect::default(),
        }
    }

    /// Handle keyboard input
    pub fn handle_key(&mut self, key: KeyEvent) -> Option<View> {
        let current = self.list_state.selected().unwrap_or(0);
        
        match key.code {
            KeyCode::Up => {
                let new = current.saturating_sub(1);
                self.list_state.select(Some(new));
                None
            }
            KeyCode::Down => {
                let max = self.menu_items.len().saturating_sub(1);
                let new = (current + 1).min(max);
                self.list_state.select(Some(new));
                None
            }
            KeyCode::Enter => {
                self.menu_items.get(current).map(|item| item.view)
            }
            _ => None,
        }
    }

    /// Handle mouse movement
    pub fn handle_mouse_move(&mut self, coords: (u16, u16)) {
        self.mouse_coords = coords;
        
        // Check if mouse is over menu
        if self.is_mouse_in_menu() {
            let index = self.get_menu_index_at_mouse();
            if let Some(index) = index {
                self.list_state.select(Some(index));
            }
        }
    }

    /// Handle mouse click
    pub fn handle_click(&mut self, _button: MouseButton) -> Option<View> {
        if self.is_mouse_in_menu() {
            if let Some(index) = self.get_menu_index_at_mouse() {
                return self.menu_items.get(index).map(|item| item.view);
            }
        }
        None
    }

    /// Render the splash screen
    pub fn view(&mut self, f: &mut Frame) {
        // Calculate layout
        let menu_height = (self.menu_items.len() + 2) as u16; // +2 for borders
        
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(27),    // ASCII art + title
                Constraint::Length(3),      // Spacer
                Constraint::Length(menu_height),  // Menu
                Constraint::Min(0),         // Rest of space
            ])
            .split(f.area());
        
        // Render intro animation
        self.intro.view(f, chunks[0]);
        
        // Calculate centered menu area
        self.menu_area = centered_rect(30, 100, chunks[2]);
        
        // Create menu list
        let items: Vec<ListItem> = self.menu_items
            .iter()
            .map(|item| ListItem::new(item.label))
            .collect();
        
        let list = List::new(items)
            .block(Block::default()
                .title("Menu")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)))
            .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black));
        
        // Render menu
        f.render_stateful_widget(list, self.menu_area, &mut self.list_state);
    }

    // Helper methods
    
    /// Check if mouse is within menu area
    fn is_mouse_in_menu(&self) -> bool {
        let x = self.mouse_coords.0;
        let y = self.mouse_coords.1;
        
        x >= self.menu_area.x
            && x < self.menu_area.right()
            && y > self.menu_area.y
            && y < self.menu_area.bottom() - 1  // -1 for bottom border
    }

    /// Get menu item index at current mouse position
    fn get_menu_index_at_mouse(&self) -> Option<usize> {
        if !self.is_mouse_in_menu() {
            return None;
        }
        
        let relative_y = self.mouse_coords.1 - self.menu_area.y - 1; // -1 for top border
        
        if relative_y < self.menu_items.len() as u16 {
            Some(relative_y as usize)
        } else {
            None
        }
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn test_menu_navigation() {
//         let mut splash = SplashModel::new();
//         
//         // Initial selection should be 0
//         assert_eq!(splash.list_state.selected(), Some(0));
//         
//         // Test down navigation
//         splash.handle_key(KeyEvent::from(KeyCode::Down));
//         assert_eq!(splash.list_state.selected(), Some(1));
//         
//         // Test up navigation
//         splash.handle_key(KeyEvent::from(KeyCode::Up));
//         assert_eq!(splash.list_state.selected(), Some(0));
//         
//         // Test selection
//         let view = splash.handle_key(KeyEvent::from(KeyCode::Enter));
//         assert_eq!(view, Some(View::Blog));
//     }
//     
//     #[test]
//     fn test_mouse_interaction() {
//         let mut splash = SplashModel::new();
//         
//         // Set up a fake menu area
//         splash.menu_area = Rect {
//             x: 10,
//             y: 10,
//             width: 20,
//             height: 5,
//         };
//         
//         // Test mouse over first item
//         splash.handle_mouse_move((15, 11));
//         assert!(splash.is_mouse_in_menu());
//         assert_eq!(splash.get_menu_index_at_mouse(), Some(0));
//         
//         // Test mouse over second item
//         splash.handle_mouse_move((15, 12));
//         assert_eq!(splash.get_menu_index_at_mouse(), Some(1));
//         
//         // Test mouse outside menu
//         splash.handle_mouse_move((5, 5));
//         assert!(!splash.is_mouse_in_menu());
//         assert_eq!(splash.get_menu_index_at_mouse(), None);
//     }
// }
