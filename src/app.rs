// src/app.rs - Updated with proper router integration
use ratzilla::{
    event::{KeyCode, KeyEvent, MouseButton},
};
use ratatui::Frame;
use gloo::events::EventListener;

mod router;
use router::{Router, View};

mod models;
mod tui_helpers;
// mod web_sys_helpers;
// pub mod markdown_renderer;

use models::splash::SplashModel;
//use blog::BlogModel;
use models::intro::IntroModel;
//use about::AboutModel;

/// Application messages - simplified and focused
pub enum Msg {
    // Navigation
    Navigate(String),
    NavigateBack,
    NavigateToView(View),
    
    // UI Events
    KeyPress(KeyEvent),
    MouseMove((u16, u16)),
    MouseClick(MouseButton),
    ScrollVert(i16),
    
    // Data Events
    //BlogDataLoaded(Vec<blog::BlogEntry>),
    //TagsLoaded(Vec<blog::Tag>),
    //BlogContentLoaded(String),
    LoadingError(String),
}

/// Main application state
pub struct App {
    router: Router,
    current_view: View,
    
    // View models
    splash: SplashModel,
    //blog: BlogModel,
    //about: AboutModel,
    intro: IntroModel,
    
    // Event handling
    popstate_listener: Option<EventListener>,
    tx: flume::Sender<Msg>,
    rx: flume::Receiver<Msg>,
    
    // UI state
    loading: bool,
    error: Option<String>,
}

impl App {
    pub fn new(tx: flume::Sender<Msg>, rx: flume::Receiver<Msg>) -> Result<Self, Box<dyn std::error::Error>> {
        let router = Router::new()?;
        let window = web_sys::window().ok_or("No window")?;
        
        // Get initial route from current URL
        let initial_path = window.location().pathname().map_err(|_| router::RouterError::WindowError)?;
        let current_view = router.view_for_path(&initial_path).unwrap_or(View::Splash);
        
        Ok(Self {
            router,
            current_view,
            intro: IntroModel::new(),
            splash: SplashModel::new(),
            //blog: BlogModel::new(tx.clone()),
            //about: AboutModel::new(),
            popstate_listener: None,
            tx,
            rx,
            loading: false,
            error: None,
        })
    }
    
    /// Initialize the app with event listeners
    pub fn init(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Setup popstate listener for browser navigation
        let tx = self.tx.clone();
        let window = web_sys::window().ok_or("No window")?;
        
        let popstate_listener = EventListener::new(&window, "popstate", move |_| {
            let window = web_sys::window().unwrap();
            let path = window.location().pathname().unwrap_or_else(|_| "/".to_string());
            let _ = tx.send(Msg::Navigate(path));
        });
        
        self.popstate_listener = Some(popstate_listener);
        
        // Navigate to initial route
        let initial_path = window.location().pathname().map_err(|_| router::RouterError::WindowError)?;
        self.handle_navigation(initial_path)?;
        
        Ok(())
    }

    /// Main update function - handles all messages
    pub fn update(&mut self, msg: Msg) -> Result<(), Box<dyn std::error::Error>> {
        match msg {
            Msg::Navigate(path) => {
                self.handle_navigation(path)?;
            }
            
            Msg::NavigateBack => {
                self.router.go_back()?;
            }
            
            Msg::NavigateToView(view) => {
                let url = self.router.url_for(view, None);
                self.handle_navigation(url)?;
            }
            
            Msg::KeyPress(key_event) => {
                self.handle_key_event(key_event);
            }
            
            Msg::MouseMove(coords) => {
                self.handle_mouse_move(coords);
            }
            
            Msg::MouseClick(button) => {
                self.handle_mouse_click(button);
            }
            
            Msg::ScrollVert(delta) => {
                self.handle_scroll(delta);
            }
            
            // Msg::BlogDataLoaded(entries) => {
            //     self.blog.set_entries(entries);
            //     self.loading = false;
            // }
            // 
            // Msg::TagsLoaded(tags) => {
            //     self.blog.set_tags(tags);
            // }
            // 
            // Msg::BlogContentLoaded(content) => {
            //     self.blog.set_content(content);
            //     self.loading = false;
            // }
            
            Msg::LoadingError(error) => {
                self.error = Some(error);
                self.loading = false;
            }
        }
        
        Ok(())
    }
    
    /// Handle navigation to a new route
    fn handle_navigation(&mut self, path: String) -> Result<(), Box<dyn std::error::Error>> {
        let nav_result = self.router.navigate_to(&path)?;
        self.current_view = nav_result.view;
        
        // Handle view-specific initialization
        // match nav_result.view {
        //     View::Blog => {
        //         self.loading = true;
        //         self.blog.load_index();
        //     }
        //     
        //     View::BlogPost => {
        //         if let Some(slug) = nav_result.params.params.get("slug") {
        //             self.loading = true;
        //             self.blog.load_post(slug);
        //             
        //             // Handle tags from fragment
        //             if let Some(fragment) = &nav_result.params.fragment {
        //                 self.blog.filter_by_tag(fragment);
        //             }
        //         }
        //     }
        //     
        //     _ => {}
        // }
        
        Ok(())
    }
    
    /// Render the current view
    pub fn render(&mut self, frame: &mut Frame) {
        // Clear any errors after displaying them
        if self.error.is_some() {
            self.render_error(frame);
            return;
        }
        
        // Show loading indicator if needed
        if self.loading {
            self.render_loading(frame);
            return;
        }
        
        // Render current view
        match self.current_view {
            View::Splash => self.splash.view(frame),
            View::Blog | View::BlogPost => self.render_404(frame),//self.blog.view(frame),
            View::About => self.render_404(frame),//self.about.view(frame),
            View::NotFound => self.render_404(frame),
        }
        
        // Process any pending messages
        while let Ok(msg) = self.rx.try_recv() {
            let _ = self.update(msg);
        }
    }
    
    /// Handle keyboard events
    fn handle_key_event(&mut self, key_event: KeyEvent) {
        // Global shortcuts
        match key_event.code {
            KeyCode::Esc => {
                let _ = self.update(Msg::NavigateToView(View::Splash));
            }
            KeyCode::Backspace => {
                let _ = self.update(Msg::NavigateBack);
            }
            _ => {
                // Delegate to current view
                match self.current_view {
                    View::Splash => {
                        if let Some(view) = self.splash.handle_key(key_event) { 
                            let _ = self.update(Msg::NavigateToView(view));
                        }
                    },
                    View::Blog | View::BlogPost =>  {},//self.blog.handle_key(key_event),
                    _ => {}
                }
            }
        }
    }
    
    /// Handle mouse movement
    fn handle_mouse_move(&mut self, coords: (u16, u16)) {
        match self.current_view {
            View::Splash => self.splash.handle_mouse_move(coords),
            // View::Blog | View::BlogPost => self.blog.handle_mouse_move(coords),
            _ => {}
        }
    }
    
    /// Handle mouse clicks
    fn handle_mouse_click(&mut self, button: MouseButton) {
        match self.current_view {
            View::Splash => {
                if let Some(view) = self.splash.handle_click(button) {
                    let _ = self.update(Msg::NavigateToView(view));
                }
            }
            // View::Blog | View::BlogPost => {
            //     if let Some(action) = self.blog.handle_click(button) {
            //         match action {
            //             blog::BlogAction::OpenPost(slug) => {
            //                 let url = format!("/blog/{}", slug);
            //                 let _ = self.update(Msg::Navigate(url));
            //             }
            //             blog::BlogAction::FilterByTag(tag) => {
            //                 let url = format!("/blog#{}", tag);
            //                 let _ = self.update(Msg::Navigate(url));
            //             }
            //         }
            //     }
            // }
            _ => {}
        }
    }
    
    /// Handle scroll events
    fn handle_scroll(&mut self, delta: i16) {
         match self.current_view {
             //View::Blog | View::BlogPost => self.blog.handle_scroll(delta),
             _ => {}
         }
    }
    
    /// Render loading indicator
    fn render_loading(&self, frame: &mut Frame) {
        use ratatui::prelude::*;
        use ratatui::widgets::{Block, Borders, Paragraph};
        
        let area = tui_helpers::centered_rect(30, 10, frame.area());
        let loading = Paragraph::new("Loading...")
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL));
        
        frame.render_widget(loading, area);
    }
    
    /// Render error message
    fn render_error(&self, frame: &mut Frame) {
        use ratatui::prelude::*;
        use ratatui::widgets::{Block, Borders, Paragraph};
        
        if let Some(error) = &self.error {
            let area = tui_helpers::centered_rect(50, 20, frame.area());
            let error_widget = Paragraph::new(format!("Error: {}", error))
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::Red))
                .block(Block::default().borders(Borders::ALL).title("Error"));
            
            frame.render_widget(error_widget, area);
        }
    }
    
    /// Render 404 page
    fn render_404(&self, frame: &mut Frame) {
        use ratatui::prelude::*;
        use ratatui::widgets::{Block, Borders, Paragraph};
        
        let area = tui_helpers::centered_rect(40, 15, frame.area());
        let not_found = Paragraph::new("404 - Page Not Found\n\nPress ESC to return home")
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL));
        
        frame.render_widget(not_found, area);
    }
}
