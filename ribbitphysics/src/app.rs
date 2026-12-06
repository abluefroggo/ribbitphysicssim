use crate::simulation::*;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use std::thread;
use std::time::{Duration, Instant};

const FIXED_DT: f64 = 1.0 / 60.0;

#[derive(Default)]
pub struct App {
    window: Option<Window>,
    sim: Simulation,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = event_loop
                .create_window(Window::default_attributes().with_title("Ribbit Physics"))
                .unwrap();
            self.window = Some(window);
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::Resized(s) => {
                println!("New Width: {} New Height: {}", s.width, s.height)
            }
            WindowEvent::RedrawRequested => {}
            WindowEvent::CursorMoved { position, .. } => {
                println!("x: {} y: {}", position.x, position.y);
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key,
                        state,
                        repeat,
                        ..
                    },
                ..
            } => {
                if state == ElementState::Pressed && !repeat {
                    match physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => {
                            event_loop.exit();
                        }
                        PhysicalKey::Code(KeyCode::Space) => {
                            self.sim.toggle_pause();
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}
