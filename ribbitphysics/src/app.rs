use crate::render::Renderer;
use crate::simulation::*;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use std::sync::Arc;
use std::time::{Duration, Instant};

const FIXED_DT: f64 = 1.0 / 60.0;

pub struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    pub sim: Simulation,
    last_update: Instant,
    accumulator: Duration,
    last_outpt: Instant,
}

impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            renderer: None,
            sim: Simulation::default(),
            last_update: Instant::now(),
            accumulator: Duration::ZERO,
            last_outpt: Instant::now(),
        }
    }
}

impl ApplicationHandler for App {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.sim.is_running() {
            self.advance_sim();
            if let Some(window) = &self.window {
                window.request_redraw();
            }

            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + Duration::from_secs_f64(FIXED_DT),
            ));
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = Arc::new(
                event_loop
                    .create_window(Window::default_attributes().with_title("Ribbit Physics"))
                    .unwrap(),
            );
            let renderer = pollster::block_on(Renderer::new(window.clone()));
            self.renderer = Some(renderer);
            self.window = Some(window);
            self.window.as_ref().unwrap().request_redraw();
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::Resized(s) => {
                //println!("New Width: {} New Height: {}", s.width, s.height);
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(s.width, s.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    if let Some(particle) = self.sim.particles().first() {
                        renderer.render(particle);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                //println!("x: {} y: {}", position.x, position.y);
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
                            println!("Escape pressed, stopping");
                            event_loop.exit();
                        }
                        PhysicalKey::Code(KeyCode::Space) => {
                            self.sim.toggle_pause();
                            if self.sim.is_running() {
                                self.last_update = Instant::now();
                                self.accumulator = Duration::ZERO;
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyR) => {
                            self.sim.reset();
                            self.last_update = Instant::now();
                            self.accumulator = Duration::ZERO;
                            if let Some(window) = &self.window {
                                window.request_redraw();
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyW) => {
                            self.sim.particles[0].velocity.y += 1.0;
                            if let Some(window) = &self.window {
                                window.request_redraw();
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyS) => {
                            self.sim.particles[0].velocity.y -= 1.0;
                            if let Some(window) = &self.window {
                                window.request_redraw();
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

impl App {
    fn advance_sim(&mut self) {
        let dt = Duration::from_secs_f64(FIXED_DT);
        let curr_time = Instant::now();
        let elapsed = curr_time - self.last_update;

        self.last_update = curr_time;
        self.accumulator += elapsed.min(Duration::from_millis(250));

        if self.sim.is_running() {
            while self.accumulator >= dt {
                self.sim.update(FIXED_DT);
                self.accumulator -= dt;
            }
            if curr_time - self.last_outpt >= Duration::from_secs(1) {
                for (i, particle) in self.sim.particles().iter().enumerate() {
                    let pos = particle.position();
                    println!("Particle {}: ({:.2}, {:.2})", i, pos.x, pos.y);
                }
                self.last_outpt = curr_time;
            }
        }
    }
}
