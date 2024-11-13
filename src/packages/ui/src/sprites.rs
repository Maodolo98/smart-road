use sdl2::render::{Texture, TextureCreator};
use std::collections::HashMap;
use sdl2::video::WindowContext;
use sdl2::image::LoadTexture;
use model::direction::Cardinal;

pub struct Sprites<'a> {
    pub cars: HashMap<u32, Vec<Texture<'a>>>
}

impl<'a> Sprites<'a> {
    pub fn new(texture_creator: &'a TextureCreator<WindowContext>) -> Sprites<'a> {
        let mut cars = HashMap::<u32, Vec<Texture<'a>>>::new();

        let mut i = 1;
        for id in ["a","b","c"] {
            let mut textures = vec![];
            for j in 1..5 {
                let file_name = format!("assets/img/car_{}_{}.png", id, j);
                textures.push(texture_creator.load_texture(file_name).unwrap());
            }
            cars.insert(i, textures);
            i+=1;
        }

        return Sprites{cars};
    }

    pub fn get_car_sprite(&self, id: u32, dir: Cardinal) -> &Texture {
        let dir_id = match dir {
            Cardinal::W => 0,
            Cardinal::N => 1,
            Cardinal::E => 2,
            Cardinal::S => 3
        };
        return &self.cars.get(&id).unwrap()[dir_id];
    }
}
