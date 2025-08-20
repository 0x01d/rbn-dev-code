mod app;

fn main() {
    run();
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    use ratatui::Terminal;
    use ratzilla::{
        CanvasBackend, WebRenderer, event::MouseEventKind
    };   
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    // Create terminal
    let backend = CanvasBackend::new()?;
    let mut terminal = Terminal::new(backend)?;

    // Create app with message channel
    let (tx, rx) = flume::unbounded::<app::Msg>();
    let mut app = app::App::new(tx.clone(), rx)?;
    app.init()?;

    // Setup event handlers
    let tx_keys = tx.clone();
    terminal.on_key_event(move |key_event| {
        let _ = tx_keys.send(app::Msg::KeyPress(key_event));
    });

    let tx_mouse = tx.clone();
    terminal.on_mouse_event(move |mouse_event| {
        match mouse_event.kind {
            MouseEventKind::Moved => {
                let _ = tx_mouse.send(app::Msg::MouseMove((mouse_event.col, mouse_event.row)));
            }
            MouseEventKind::ButtonUp(button) => {
                let _ = tx_mouse.send(app::Msg::MouseClick(button));
            }
            MouseEventKind::Wheel { delta_row, .. } => {
                let _ = tx_mouse.send(app::Msg::ScrollVert(delta_row));
            }
            _ => {}
        }
    });

    // Main render loop
    terminal.draw_web(move |frame| {
        app.render(frame);
    });

    Ok(())
}
