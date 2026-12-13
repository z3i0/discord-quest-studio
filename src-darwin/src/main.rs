use std::env;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

#[derive(Debug)]
struct Config {
    title: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            title: "Discord Quest Studio".to_string(),
        }
    }
}

fn parse_args() -> Config {
    let args: Vec<String> = env::args().collect();
    let mut config = Config::default();
    let mut i = 1;

    while i < args.len() {
        match args[i].as_str() {
            "--title" => {
                if i + 1 < args.len() {
                    config.title = args[i + 1].clone();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    config
}

struct DummyApp {
    config: Config,
    window: Option<Window>,
}

impl ApplicationHandler for DummyApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = WindowAttributes::default()
            .with_title(&self.config.title)
            .with_visible(true)
            .with_resizable(true);

        match event_loop.create_window(attrs) {
            Ok(window) => {
                self.window = Some(window);
            }
            Err(err) => {
                eprintln!("Failed to create window: {err}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
        }
    }
}

fn main() {
    let config = parse_args();
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    let mut app = DummyApp {
        config,
        window: None,
    };

    event_loop
        .run_app(&mut app)
        .expect("Failed to run event loop");
}
