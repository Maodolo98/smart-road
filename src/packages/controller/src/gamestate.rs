use sdl2::{render::TextureCreator, video::WindowContext, image::LoadTexture};
use std::collections::HashMap;
use std::path::Path;
use cores::core::*;
use model::vehicule::*;
//use crate::vehicule::*;


// Add these constants to your draw.rs file
pub const VEHICLE_WIDTH: u32 = 30;
pub const VEHICLE_HEIGHT: u32 = 30;

// Add this struct to maintain game state
pub struct GameState<'r> {
    pub vehicles: Vec<Vehicle>,
    pub vehicle_textures: HashMap<Direction, sdl2::render::Texture<'r>>,
    pub next_vehicle_id: u32,
}

impl<'r> GameState<'r>{
    pub fn new(texture_creator: &'r TextureCreator<WindowContext>) -> Result<Self, String> {
        let mut vehicle_textures = HashMap::new();

        // Load textures for each direction
        let north_texture = texture_creator.load_texture(Path::new("assets/vehicle_north.png"))?;
        let south_texture = texture_creator.load_texture(Path::new("assets/vehicle_south.png"))?;
        let east_texture = texture_creator.load_texture(Path::new("assets/vehicle_east.png"))?;
        let west_texture = texture_creator.load_texture(Path::new("assets/vehicle_west.png"))?;

        vehicle_textures.insert(Direction::North, north_texture);
        vehicle_textures.insert(Direction::South, south_texture);
        vehicle_textures.insert(Direction::East, east_texture);
        vehicle_textures.insert(Direction::West, west_texture);

        Ok(Self {
            vehicles: Vec::new(),
            vehicle_textures,
            next_vehicle_id: 0,
        })
    }

    pub fn spawn_vehicle(&mut self, direction: Direction) {
        let vehicle = Vehicle::generate_vehicle(self.next_vehicle_id, direction);
        self.vehicles.push(vehicle);
        self.next_vehicle_id += 1;
    }

    pub fn update(&mut self) {
        for vehicle in &mut self.vehicles {
            vehicle.move_vehicle();
        }
        // Remove vehicles that are out of bounds
        self.vehicles.retain(|v| {
            v.position.0 >= -(WINDOW_WIDTH as f32) * 2.0
                && v.position.0 <= WINDOW_WIDTH as f32 * 2.0
                && v.position.1 >= -(WINDOW_HEIGHT as f32) * 2.0
                && v.position.1 <= WINDOW_HEIGHT as f32 * 2.0
        });
    }
}