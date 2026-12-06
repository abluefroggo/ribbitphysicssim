use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

#[derive(Debug, PartialEq, Eq)]
pub enum ExecutionState {
    Running,
    Paused,
    Stopped,
    Error(String),
}

struct Simulation {
    exec_state: ExecutionState,
}

impl Default for Simulation {
    fn default() -> Self {
        Self {
            exec_state: ExecutionState::Paused,
        }
    }
}

#[derive(Default)]
struct App {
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
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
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
                            if self.sim.exec_state == ExecutionState::Paused {
                                self.sim.exec_state = ExecutionState::Running;
                                println!("running");
                            } else {
                                self.sim.exec_state = ExecutionState::Paused;
                                println!("paused");
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}
