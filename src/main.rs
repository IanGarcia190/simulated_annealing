use macroquad::math::Vec2;
use macroquad::prelude::*;
use macroquad::rand;

const PARTICLE_RADIUS: f32 = 10.0;

fn window() -> Conf {
    Conf {
        window_title: "A Game".to_string(),
        window_width: 800,
        window_height: 600,
        platform: miniquad::conf::Platform {
            swap_interval: Some(1), // 0: unlimited, 1: 60fps, 2: 30fps
            ..Default::default()
        },
        ..Default::default()
    }
}
//-------------Main Loop--------------------------------------------------------

struct Particle {
    position: Vec2,
    radius: f32,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            position: Vec2::new(0.0, 0.0),
            radius: 10.0,
        }
    }
}

fn generate_particles(amount: i32) -> Vec<Particle> {
    let mut particles = Vec::new();
    for _ in 0..amount {
        let rand_x = rand::gen_range(0.0 + PARTICLE_RADIUS, screen_width() - PARTICLE_RADIUS);
        let rand_y = rand::gen_range(0.0 + PARTICLE_RADIUS, screen_height() - PARTICLE_RADIUS);
        particles.push(Particle {
            position: Vec2::new(rand_x, rand_y),
            ..Particle::default()
        })
    }
    particles
}

fn draw_particles(particles: &[Particle]) {
    for particle in particles {
        draw_circle(
            particle.position.x,
            particle.position.y,
            particle.radius,
            BLUE,
        );
    }
}

#[macroquad::main(window)]
async fn main() {
    macroquad::rand::srand(miniquad::date::now() as u64);
    let amount = 20;

    let mut particles = generate_particles(amount);

    loop {
        clear_background(BLACK);

        if is_key_pressed(KeyCode::Space) {
            particles = generate_particles(amount);
        }
        if is_key_pressed(KeyCode::Q) {
            break;
        }
        draw_particles(&particles);

        next_frame().await
    }
}
