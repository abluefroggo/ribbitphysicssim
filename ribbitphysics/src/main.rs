mod app;
mod math;
mod render;
mod simulation;

use app::App;
use math::Vec2d;
use simulation::Particle;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = app::App::default();
    app.sim.add_particle(Particle::new(
        Vec2d::new(0.0, 0.0),
        Vec2d::new(0.0, 0.0),
        Vec2d::new(0.0, -9.8),
        1.0,
    ));
    event_loop.run_app(&mut app).unwrap();
}
