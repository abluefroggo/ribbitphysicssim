use crate::math::Vec2d;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq, Eq)]
pub enum ExecutionState {
    Running,
    Paused,
    Stopped,
    Error(String),
}

#[derive(Debug, PartialEq)]
pub struct Particle {
    position: Vec2d,
    velocity: Vec2d,
    acceleration: Vec2d,
    pub mass: f64,
}

pub struct Simulation {
    exec_state: ExecutionState,
}

impl Default for Simulation {
    fn default() -> Self {
        Self {
            exec_state: ExecutionState::Paused,
        }
    }
}

impl Simulation {
    pub fn toggle_pause(&mut self) {
        if self.exec_state == ExecutionState::Paused {
            self.exec_state = ExecutionState::Running;
            println!("running");
        } else {
            self.exec_state = ExecutionState::Paused;
            println!("paused");
        }
    }
    pub fn update(p: &mut Particle, dt: f64) {
        p.position += p.velocity * dt + p.acceleration * 0.5 * dt.powi(2);
        p.velocity += p.acceleration * dt;
    }
    pub fn run(&mut self, p: &mut Particle) {
        let step = Duration::from_millis(30);
        let dt = step.as_secs_f64();
        let mut last = Instant::now();
        while self.exec_state == ExecutionState::Running {
            let now = Instant::now();
            if let Some(elapsed) = now.checked_duration_since(last) {
                if elapsed >= step {
                    Self::update(p, dt);
                    last = now;
                }
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}
