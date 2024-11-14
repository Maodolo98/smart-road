use sdl2::render::{Texture, TextureCreator};
use std::collections::HashMap;
use sdl2::video::WindowContext;
use sdl2::image::LoadTexture;
use model::direction::Cardinal;


// Structure `Sprites` qui contient les textures des voitures organisées par identifiant
pub struct Sprites<'a> {
    pub cars: HashMap<u32, Vec<Texture<'a>>>
}

impl<'a> Sprites<'a> {
    // Méthode pour initialiser et charger les textures des voitures
    pub fn new(texture_creator: &'a TextureCreator<WindowContext>) -> Sprites<'a> {
        let mut cars = HashMap::<u32, Vec<Texture<'a>>>::new();

        // Compteur d'ID pour chaque type de voiture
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
        // Retourne l'objet `Sprites` contenant les textures organisées par identifiant de voiture
        return Sprites{cars};
    }

    // Méthode pour obtenir la texture d'une voiture en fonction de son ID et de sa direction
    pub fn get_car_sprite(&self, id: u32, dir: Cardinal) -> &Texture {
                
        // Conversion de la direction en un index pour obtenir la bonne texture dans le vecteur
        let dir_id = match dir {
            Cardinal::W => 0,
            Cardinal::N => 1,
            Cardinal::E => 2,
            Cardinal::S => 3
        };
        return &self.cars.get(&id).unwrap()[dir_id];
    }
}
