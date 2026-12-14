use crate::math::Vec2d;

#[derive(Debug, PartialEq, Eq)]
pub enum ExecutionState {
    Running,
    Paused,
    Stopped,
    Error(String),
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Particle {
    position: Vec2d,
    pub velocity: Vec2d,
    acceleration: Vec2d,
    pub mass: f64,
}

impl Particle {
    pub fn new(position: Vec2d, velocity: Vec2d, acceleration: Vec2d, mass: f64) -> Self {
        Self {
            position,
            velocity,
            acceleration,
            mass,
        }
    }
    pub fn update(&mut self, dt: f64) {
        self.position += self.velocity * dt + self.acceleration * 0.5 * dt.powi(2);
        self.velocity += self.acceleration * dt;
        if self.position.y < -25.0 {
            self.position.y = 10.0;
        }
    }
    pub fn position(&self) -> Vec2d {
        self.position
    }

    pub fn velocity(&self) -> Vec2d {
        self.velocity
    }
    pub fn acceleration(&self) -> Vec2d {
        self.acceleration
    }

    pub fn todisp(&self) -> String {
        format!(
            "x: {:.2} y: {:.2} \nvx: {:.2} vy: {:.2} \nax: {:.2} ay{:.2}",
            self.position.x,
            self.position.y,
            self.velocity.x,
            self.velocity.y,
            self.acceleration.x,
            self.acceleration.y,
        )
    }
}

pub struct Simulation {
    exec_state: ExecutionState,
    pub particles: Vec<Particle>,
    particles_init: Vec<Particle>,
}

impl Default for Simulation {
    fn default() -> Self {
        Self {
            exec_state: ExecutionState::Paused,
            particles: vec![],
            particles_init: vec![],
        }
    }
}

impl Simulation {
    pub fn is_running(&self) -> bool {
        if self.exec_state == ExecutionState::Running {
            return true;
        }
        false
    }
    pub fn toggle_pause(&mut self) {
        match self.exec_state {
            ExecutionState::Paused => {
                self.exec_state = ExecutionState::Running;
                println!("running");
            }
            ExecutionState::Running => {
                self.exec_state = ExecutionState::Paused;
                println!("paused");
            }
            _ => {}
        }
    }
    pub fn add_particle(&mut self, particle: Particle) {
        self.particles.push(particle);
        self.particles_init.push(particle);
    }

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    pub fn update(&mut self, dt: f64) {
        for particle in &mut self.particles {
            particle.update(dt);
        }
    }

    pub fn reset(&mut self) {
        self.particles = self.particles_init.clone();
    }
    // pub fn run(&mut self, p: &mut Particle) {
    //     let step = Duration::from_millis(30);
    //     let dt = step.as_secs_f64();
    //     let mut last = Instant::now();
    //     while self.exec_state == ExecutionState::Running {
    //         let now = Instant::now();
    //         if let Some(elapsed) = now.checked_duration_since(last) {
    //             if elapsed >= step {
    //                 Self::update(p, dt);
    //                 last = now;
    //             }
    //         }
    //         thread::sleep(Duration::from_millis(5));
    //     }
    // }
}
