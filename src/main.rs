use macroquad::math::Vec2;
use macroquad::prelude::*;
use macroquad::rand::ChooseRandom;

const PARTICLE_RADIUS: f32 = 10.0;
const GRAVITY: f32 = 10.0;
//----------------------------Window Configuration------------------------------------------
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

//-------------------------------------------Structs---------------------------------------------
struct Particle {
    position: Vec2,
    radius: f32,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            position: Vec2::new(0.0, 0.0),
            radius: PARTICLE_RADIUS,
        }
    }
}

//-------------Main Loop--------------------------------------------------------
#[macroquad::main(window)]
async fn main() {
    macroquad::rand::srand(miniquad::date::now() as u64);
    let amount = 4;

    let grid_points = make_grid(7, 7);
    let mut particles = generate_particles(amount, &grid_points);
    let mut current_energy = evaluate_energy(&particles);

    loop {
        clear_background(BLACK);

        if is_key_pressed(KeyCode::Space) {
            particles = generate_particles(amount, &grid_points);
        }
        if is_key_pressed(KeyCode::Q) {
            break;
        }
        draw_particles(&particles);

        let new_energy = evaluate_energy(&particles);
        if new_energy >= current_energy {
            current_energy = new_energy;
        } else if new_energy < current_energy {
            //TODO: Get probability of acceptance
        }

        next_frame().await
    }
}

fn evaluate_energy(particles: &[Particle]) -> f32 {
    let mut global_potential = 0.0;
    for particle in particles {
        global_potential += particle.position.y * GRAVITY;
    }

    let mut interparticle_potential = 0.0;
    for i in 0..particles.len() {
        for j in (i + 1)..particles.len() {
            interparticle_potential += Vec2::distance(particles[i].position, particles[j].position);
        }
    }

    global_potential + interparticle_potential
}

fn generate_particles(amount: u32, grid_points: &[Vec2]) -> Vec<Particle> {
    let mut particles = Vec::with_capacity(amount as usize);
    let mut already_chosen = Vec::new();
    for _ in 0..amount {
        let mut chosen_position = grid_points.choose().unwrap();
        //Naive approach to continue randomly selecting grid points until a new one is selected.
        while already_chosen.contains(&chosen_position) {
            chosen_position = grid_points.choose().unwrap();
        }
        already_chosen.push(chosen_position);
        particles.push(Particle {
            position: *chosen_position,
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

fn make_grid(x_lines: i32, y_lines: i32) -> Vec<Vec2> {
    //Here we established a number of positions available horizontally as dictated by splitting up
    //the window width. We then do the same for the height.
    //We can place these as Vec2's into a Vector data structure and return it.

    let mut grid_points: Vec<Vec2> = Vec::new();

    let x_spacing = screen_width() / x_lines as f32;
    let y_spacing = screen_height() / y_lines as f32;

    let x_positions = make_range(0.0 + x_spacing, screen_width(), x_spacing);
    let y_positions = make_range(0.0 + y_spacing, screen_height(), y_spacing);

    for x_pos in &x_positions {
        for y_pos in &y_positions {
            let new_point = Vec2::new(*x_pos, *y_pos);
            grid_points.push(new_point);
        }
    }
    grid_points
}

fn make_range(start: f32, stop: f32, step: f32) -> Vec<f32> {
    let mut range = Vec::new();
    let mut current = start;
    while current < stop {
        range.push(current);
        current += step;
    }
    range
}
