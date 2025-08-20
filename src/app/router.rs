// src/app/router.rs
use matchit::{Match, Router as MatchitRouter};
use std::collections::HashMap;
use web_sys::{window, Window, History, Location};
use wasm_bindgen::JsValue;

/// Route parameters extracted from the URL
#[derive(Debug, Clone, Default)]
pub struct RouteParams {
    pub params: HashMap<String, String>,
    pub query: HashMap<String, String>,
    pub fragment: Option<String>,
}

/// A route definition with its handler
#[derive(Debug, Clone)]
pub struct Route {
    pub path: String,
    pub view: View,
}

/// Available views in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Splash,
    Blog,
    BlogPost,
    About,
    NotFound,
}

impl View {
    /// Get the title for the browser tab
    pub fn title(&self) -> &'static str {
        match self {
            View::Splash => "rbn.dev",
            View::Blog => "Blog - rbn.dev",
            View::BlogPost => "Post - rbn.dev",
            View::About => "About - rbn.dev",
            View::NotFound => "404 - rbn.dev",
        }
    }

    /// Check if this view requires data loading
    pub fn requires_data(&self) -> bool {
        matches!(self, View::Blog | View::BlogPost)
    }
}

/// Main router for the application
pub struct Router {
    matcher: MatchitRouter<View>,
    current_route: Option<Route>,
    current_params: RouteParams,
    history: History,
    location: Location,
}

impl Router {
    /// Create a new router with all application routes
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut matcher = MatchitRouter::new();
        
        // Define all routes
        matcher.insert("/", View::Splash)?;
        matcher.insert("/~", View::Splash)?;  // Alternative splash route
        matcher.insert("/blog", View::Blog)?;
        matcher.insert("/blog/:slug", View::BlogPost)?;
        matcher.insert("/blog/:slug/*rest", View::BlogPost)?;  // Handle nested paths
        matcher.insert("/about", View::About)?;
        
        let window = window().ok_or("No window object")?;
        let history = window.history().map_err(|_| RouterError::HistoryError)?;
        let location = window.location();
        
        Ok(Self {
            matcher,
            current_route: None,
            current_params: RouteParams::default(),
            history,
            location,
        })
    }

    /// Navigate to a new route
    pub fn navigate_to(&mut self, path: &str) -> Result<NavigationResult, RouterError> {
        let (matched_view, params) = self.match_route(path)?;
        
        // Update browser history
        self.push_state(path)?;
        
        // Update internal state
        self.current_route = Some(Route {
            path: path.to_string(),
            view: matched_view,
        });
        self.current_params = params.clone();
        
        // Update document title
        if let Some(document) = window().and_then(|w| w.document()) {
            document.set_title(matched_view.title());
        }
        
        Ok(NavigationResult {
            view: matched_view,
            params,
            previous_view: self.current_route.as_ref().map(|r| r.view),
        })
    }

    /// Navigate back in history
    pub fn go_back(&self) -> Result<(), RouterError> {
        self.history.back().map_err(|_| RouterError::HistoryError)?;
        Ok(())
    }

    /// Navigate forward in history
    pub fn go_forward(&self) -> Result<(), RouterError> {
        self.history.forward().map_err(|_| RouterError::HistoryError)?;
        Ok(())
    }

    /// Replace current history entry without adding new one
    pub fn replace_state(&self, path: &str) -> Result<(), RouterError> {
        self.history
            .replace_state_with_url(&JsValue::NULL, "", Some(path))
            .map_err(|_| RouterError::HistoryError)?;
        Ok(())
    }

    /// Handle popstate event (browser back/forward)
    pub fn handle_popstate(&mut self) -> Result<NavigationResult, RouterError> {
        let path = self.location.pathname()
            .map_err(|_| RouterError::InvalidPath)?;
        
        let hash = self.location.hash()
            .unwrap_or_default();
        
        let full_path = if hash.is_empty() {
            path
        } else {
            format!("{}{}", path, hash)
        };
        
        let (matched_view, params) = self.match_route(&full_path)?;
        
        self.current_route = Some(Route {
            path: full_path,
            view: matched_view,
        });
        self.current_params = params.clone();
        
        Ok(NavigationResult {
            view: matched_view,
            params,
            previous_view: None,
        })
    }

    /// Get current route
    pub fn current(&self) -> Option<&Route> {
        self.current_route.as_ref()
    }

    /// Get current route parameters
    pub fn params(&self) -> &RouteParams {
        &self.current_params
    }

    /// Build a URL for a given view with parameters
    pub fn url_for(&self, view: View, params: Option<HashMap<&str, &str>>) -> String {
        match view {
            View::Splash => "/".to_string(),
            View::Blog => "/blog".to_string(),
            View::BlogPost => {
                if let Some(params) = params {
                    if let Some(slug) = params.get("slug") {
                        return format!("/blog/{}", slug);
                    }
                }
                "/blog".to_string()
            },
            View::About => "/about".to_string(),
            View::NotFound => "/404".to_string(),
        }
    }

    /// Check if a path would match a route
    pub fn would_match(&self, path: &str) -> bool {
        self.match_route(path).is_ok()
    }

    /// Get the view for a specific path without navigating
    pub fn view_for_path(&self, path: &str) -> Option<View> {
        self.match_route(path).ok().map(|(view, _)| view)
    }

    // Private methods

    fn match_route(&self, path: &str) -> Result<(View, RouteParams), RouterError> {
        // Parse the full URL
        let (base_path, query_string, fragment) = self.parse_url(path);
        
        // Match the route
        let matched = self.matcher
            .at(&base_path)
            .map_err(|_| RouterError::NotFound(base_path.clone()))?;
        
        // Extract path parameters
        let mut params = HashMap::new();
        for (key, value) in matched.params.iter() {
            params.insert(key.to_string(), value.to_string());
        }
        
        // Parse query parameters
        let query = self.parse_query_string(&query_string);
        
        Ok((*matched.value, RouteParams {
            params,
            query,
            fragment,
        }))
    }

    fn parse_url(&self, path: &str) -> (String, String, Option<String>) {
        let mut base_path = path.to_string();
        let mut query_string = String::new();
        let mut fragment = None;
        
        // Extract fragment
        if let Some(hash_idx) = path.find('#') {
            fragment = Some(path[hash_idx + 1..].to_string());
            base_path = path[..hash_idx].to_string();
        }
        
        // Extract query string
        if let Some(query_idx) = base_path.find('?') {
            query_string = base_path[query_idx + 1..].to_string();
            base_path = base_path[..query_idx].to_string();
        }
        
        (base_path, query_string, fragment)
    }

    fn parse_query_string(&self, query: &str) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if query.is_empty() {
            return params;
        }
        
        for pair in query.split('&') {
            if let Some(eq_idx) = pair.find('=') {
                let key = pair[..eq_idx].to_string();
                let value = pair[eq_idx + 1..].to_string();
                params.insert(key, value);
            } else if !pair.is_empty() {
                params.insert(pair.to_string(), String::new());
            }
        }
        
        params
    }

    fn push_state(&self, path: &str) -> Result<(), RouterError> {
        self.history
            .push_state_with_url(&JsValue::NULL, "", Some(path))
            .map_err(|_| RouterError::HistoryError)?;
        Ok(())
    }
}

/// Result of a navigation action
#[derive(Debug, Clone)]
pub struct NavigationResult {
    pub view: View,
    pub params: RouteParams,
    pub previous_view: Option<View>,
}

/// Router errors
#[derive(Debug)]
pub enum RouterError {
    NotFound(String),
    InvalidPath,
    HistoryError,
    WindowError,
}

impl std::fmt::Display for RouterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RouterError::NotFound(path) => write!(f, "Route not found: {}", path),
            RouterError::InvalidPath => write!(f, "Invalid path"),
            RouterError::HistoryError => write!(f, "History API error"),
            RouterError::WindowError => write!(f, "Window object not available"),
        }
    }
}

impl std::error::Error for RouterError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_matching() {
        let router = Router::new().unwrap();
        
        assert_eq!(router.view_for_path("/"), Some(View::Splash));
        assert_eq!(router.view_for_path("/blog"), Some(View::Blog));
        assert_eq!(router.view_for_path("/blog/my-post"), Some(View::BlogPost));
        assert_eq!(router.view_for_path("/about"), Some(View::About));
        assert_eq!(router.view_for_path("/unknown"), None);
    }

    #[test]
    fn test_url_building() {
        let router = Router::new().unwrap();
        
        assert_eq!(router.url_for(View::Splash, None), "/");
        assert_eq!(router.url_for(View::Blog, None), "/blog");
        
        let mut params = HashMap::new();
        params.insert("slug", "my-post");
        assert_eq!(
            router.url_for(View::BlogPost, Some(params)),
            "/blog/my-post"
        );
    }
}
