use std::env;
use std::thread;
use std::time::Duration;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

struct Config {
    title: String,
    start_hidden: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: "Discord Quest Completer".to_string(),
            start_hidden: false,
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
            "--tray" => {
                config.start_hidden = true;
                i += 1;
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
            .with_inner_size(LogicalSize::new(360.0, 180.0))
            .with_visible(!self.config.start_hidden)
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

fn run_headless_fallback() {
    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}

fn main() {
    let config = parse_args();

    // If running in a headless session without X11/Wayland, stay alive cleanly
    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("No display available ({err}), falling back to headless mode");
            run_headless_fallback();
            return;
        }
    };

    let mut app = DummyApp {
        config,
        window: None,
    };

    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("Event loop error: {err}");
    }
}
