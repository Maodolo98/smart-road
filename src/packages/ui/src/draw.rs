use cores::core::*;
use controller::traffic::*;
use model::car::*;
use model::direction::*;
use sdl2::image::LoadTexture;
use crate::sprites::Sprites;


extern crate sdl2; 

use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;

use sdl2::video::Window;


pub fn draw_background(canvas: &mut Canvas<Window>) {
    canvas.set_draw_color(Color::RGB(50,50,50));
    canvas.clear();
    canvas.set_draw_color(Color::RGB(34,1,4));
    
    // Dessiner les quatre coins verts autour de l'intersection
    canvas.fill_rect(Rect::new(0,0,(WIDTH - ROAD_WIDTH) as u32/2 , (HEIGHT - ROAD_WIDTH) as u32 /2)).unwrap();
    canvas.fill_rect(Rect::new(0,(HEIGHT + ROAD_WIDTH) as i32/2,(WIDTH - ROAD_WIDTH) as u32/2 , (HEIGHT - ROAD_WIDTH) as u32/2)).unwrap();
    canvas.fill_rect(Rect::new((WIDTH + ROAD_WIDTH) as i32/2,0,(WIDTH - ROAD_WIDTH) as u32/2 , (HEIGHT - ROAD_WIDTH)as u32/2)).unwrap();
    canvas.fill_rect(Rect::new((WIDTH + ROAD_WIDTH) as i32/2,(HEIGHT + ROAD_WIDTH) as i32/2,(WIDTH - ROAD_WIDTH)as u32/2 , (HEIGHT - ROAD_WIDTH)as u32/2)).unwrap();

    canvas.set_draw_color(Color::RGB(255,255,255));

    // Dessiner les lignes de division entre les routes
    canvas.draw_line(Point::new(WIDTH as i32 / 2,0), Point::new(WIDTH as i32 / 2,HEIGHT as i32 /2  - ROAD_WIDTH as i32/2)).unwrap();
    canvas.draw_line(Point::new(WIDTH as i32 / 2, HEIGHT as i32/2+ ROAD_WIDTH as i32/2), Point::new(WIDTH as i32 / 2,HEIGHT as i32)).unwrap();

    // Dessiner les lignes pointillées au centre de l'intersection
    let _ = draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2,HEIGHT as i32 /2  - ROAD_WIDTH as i32/2), Point::new(WIDTH as i32 / 2, HEIGHT as i32/2+ ROAD_WIDTH as i32/2), CENTRAL_LENGTH);

    // Dessiner les lignes horizontales de division
    canvas.draw_line(Point::new(0, HEIGHT as i32 / 2), Point::new(WIDTH as i32/2 - ROAD_WIDTH as i32/2,HEIGHT as i32 / 2)).unwrap();
    canvas.draw_line(Point::new(WIDTH as i32/2 + ROAD_WIDTH as i32/2, HEIGHT as i32 / 2), Point::new(WIDTH as i32,HEIGHT as i32 / 2)).unwrap();

    let _ = draw_dashed_line(canvas, Point::new(WIDTH as i32/2 - ROAD_WIDTH as i32/2,HEIGHT as i32 / 2) , Point::new(WIDTH as i32/2 + ROAD_WIDTH as i32/2, HEIGHT as i32 / 2), CENTRAL_LENGTH);
    // Charger l'image
    let texture_creator = canvas.texture_creator();
    let texture = texture_creator.load_texture("assets/inter.png").expect("Impossible de charger l'image");

    // Calculer la position pour centrer l'image
    let target_rect = sdl2::rect::Rect::new(
    240i32,
    240i32,
    40u32,
    40u32,
);

// Afficher l'image centrée
canvas.copy(&texture, None, Some(target_rect)).expect("Erreur lors de l'affichage de l'image");
        
    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /6, 0), Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /6 ,HEIGHT as i32 /2  - ROAD_WIDTH as i32/2), SECONDARY_LENGTH);
    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /3, 0), Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /3 ,HEIGHT as i32 /2  - ROAD_WIDTH as i32/2), SECONDARY_LENGTH);
    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /6, 0), Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /6 ,HEIGHT as i32 /2  - ROAD_WIDTH as i32/2), SECONDARY_LENGTH);
    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /3, 0), Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /3 ,HEIGHT as i32 /2  - ROAD_WIDTH as i32/2), SECONDARY_LENGTH);

    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /6, HEIGHT as i32/2+ ROAD_WIDTH as i32/2), Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /6 ,HEIGHT as i32 ), SECONDARY_LENGTH);
    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /3, HEIGHT as i32/2+ ROAD_WIDTH as i32/2), Point::new(WIDTH as i32 / 2 - ROAD_WIDTH as i32 /3 ,HEIGHT as i32 ), SECONDARY_LENGTH);
    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /6, HEIGHT as i32/2+ ROAD_WIDTH as i32/2), Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /6 ,HEIGHT as i32 ), SECONDARY_LENGTH);
    let _ =draw_dashed_line(canvas, Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /3, HEIGHT as i32/2+ ROAD_WIDTH as i32/2), Point::new(WIDTH as i32 / 2 + ROAD_WIDTH as i32 /3 ,HEIGHT as i32 ), SECONDARY_LENGTH);

    let _ = draw_dashed_line(canvas,  Point::new(0, HEIGHT as i32 / 2 - ROAD_WIDTH as i32 /6), Point::new(WIDTH as i32/2 - ROAD_WIDTH as i32/2,HEIGHT as i32 / 2 - ROAD_WIDTH as i32/6) , SECONDARY_LENGTH);
    let _ = draw_dashed_line(canvas,  Point::new(0, HEIGHT as i32 / 2 - ROAD_WIDTH as i32 /3), Point::new(WIDTH as i32/2 - ROAD_WIDTH as i32/2,HEIGHT as i32 / 2 - ROAD_WIDTH as i32/3) , SECONDARY_LENGTH);
    let _ = draw_dashed_line(canvas,  Point::new(0, HEIGHT as i32 / 2 + ROAD_WIDTH as i32 /3), Point::new(WIDTH as i32/2 - ROAD_WIDTH as i32/2,HEIGHT as i32 / 2 + ROAD_WIDTH as i32/3) , SECONDARY_LENGTH);
    let _ = draw_dashed_line(canvas,  Point::new(0, HEIGHT as i32 / 2 + ROAD_WIDTH as i32 /6), Point::new(WIDTH as i32/2 - ROAD_WIDTH as i32/2,HEIGHT as i32 / 2 + ROAD_WIDTH as i32/6) , SECONDARY_LENGTH);

    let _ = draw_dashed_line(canvas,  Point::new(WIDTH as i32/2 + ROAD_WIDTH as i32/2, HEIGHT as i32 / 2 - ROAD_WIDTH as i32 /6), Point::new(WIDTH as i32,HEIGHT as i32 / 2 - ROAD_WIDTH as i32/6) , SECONDARY_LENGTH);
    let _ = draw_dashed_line(canvas,  Point::new(WIDTH as i32/2 + ROAD_WIDTH as i32/2, HEIGHT as i32 / 2 - ROAD_WIDTH as i32 /3), Point::new(WIDTH as i32,HEIGHT as i32 / 2 - ROAD_WIDTH as i32/3) , SECONDARY_LENGTH);
    let _ = draw_dashed_line(canvas,  Point::new(WIDTH as i32/2 + ROAD_WIDTH as i32/2, HEIGHT as i32 / 2 + ROAD_WIDTH as i32 /3), Point::new(WIDTH as i32,HEIGHT as i32 / 2 + ROAD_WIDTH as i32/3) , SECONDARY_LENGTH);
    let _ = draw_dashed_line(canvas,  Point::new(WIDTH as i32/2 + ROAD_WIDTH as i32/2, HEIGHT as i32 / 2 + ROAD_WIDTH as i32 /6), Point::new(WIDTH as i32,HEIGHT as i32 / 2 + ROAD_WIDTH as i32/6) , SECONDARY_LENGTH);

}


pub fn draw_simulation(canvas: &mut Canvas<Window>, simulation: &Simulation, sprites :&Sprites) {
    
    for car in &simulation.cars {
        draw_car(&car.borrow(), canvas, sprites);
    }
}

// Fonction pour dessiner une voiture sur le canvas en utilisant les informations du véhicule, du canvas, et des sprites
pub fn draw_car(car: &Vehicule, canvas: &mut Canvas<Window>, sprites :&Sprites) {
    let (width, height, dir) = get_orientation(car);
    let rect = Rect::new((car.pos.0 - width / 2) as i32, (car.pos.1 - height / 2) as i32, width as u32, height as u32);
    canvas.copy(&sprites.get_car_sprite(car.color as u32, dir), None, rect).unwrap();
}

// Fonction pour dessiner une ligne pointillée entre deux points (start et end) avec une longueur de tiret spécifiée
fn draw_dashed_line(canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, start: Point, end: Point, dash_length: i32) -> Result<(), String> {
        
    // Calculer la différence de coordonnées entre le point de départ et le point de fin
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    
    // Calculer la distance entre le point de départ et le point de fin en utilisant la formule de la distance euclidienne
    let distance = ((dx * dx + dy * dy) as f64).sqrt() as i32;
    let num_dashes = distance / dash_length;
    
    for i in 0..num_dashes {
        let t_start = i as f64 / num_dashes as f64;
        let t_end = (i as f64 + 0.5) / num_dashes as f64;
        
        let x1 = (start.x as f64 * (1.0 - t_start) + end.x as f64 * t_start) as i32;
        let y1 = (start.y as f64 * (1.0 - t_start) + end.y as f64 * t_start) as i32;
        
        let x2 = (start.x as f64 * (1.0 - t_end) + end.x as f64 * t_end) as i32;
        let y2 = (start.y as f64 * (1.0 - t_end) + end.y as f64 * t_end) as i32;
        
        canvas.draw_line(Point::new(x1, y1), Point::new(x2, y2))?;
    }
    
    Ok(())
}

// Fonction pour dessiner des statistiques sous forme de texte sur le canvas
pub fn draw_stats(canvas: &mut Canvas<Window>, stats: String) {
    let ttf_context = sdl2::ttf::init().unwrap();
    let font_path = "assets/font/Roboto-Black.ttf";
    let font = ttf_context.load_font(font_path, 15).unwrap();
    
    canvas.set_draw_color(Color::RGBA(0, 0, 0, 255));
    canvas.clear();
    
    let lines: Vec<&str> = stats.split('\n').collect();
    let mut y_offset = 100;

    for line in lines {        
        let surface = font.render(line)
            .blended(Color::RGBA(255, 255, 255, 255))
            .unwrap();
        let texture_creator = canvas.texture_creator();
        let texture = texture_creator.create_texture_from_surface(&surface).unwrap();
        
        canvas.copy(&texture, None, Some(Rect::new(100, y_offset, surface.width(), surface.height()))).unwrap();
        y_offset += surface.height() as i32 + 5; 
    }
  
    canvas.present();
}
// Fonction pour obtenir l'orientation d'une voiture en fonction de sa direction et de son origine
fn get_orientation(car: &Vehicule)-> (i32, i32, Cardinal) {
    let width : i32;
    let height : i32;
    let dir : Cardinal;
    
    // Déterminer l'orientation en fonction de la direction actuelle de la voiture
    match car.direction {
        Direction::Straight => {
            match car.from {
                Cardinal::S => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::N}
                Cardinal::N => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::S},
                Cardinal::W => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::E} 
                Cardinal::E => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::W}
            }
        }
        Direction::Right => {
            match car.turned {
                false => {
                    match car.from {
                        Cardinal::S => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::N},
                        Cardinal::N => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::S},
                        Cardinal::W => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::E} 
                        Cardinal::E => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::W}
                    }
                } 
                true => {
                    match car.from {
                        Cardinal::S => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::E},
                        Cardinal::N => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::W},
                        Cardinal::W => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::S}  
                        Cardinal::E => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::N}
                    }
                }
            }
        }

        Direction::Left => {
            match car.turned {
                false => {
                    match car.from {
                        Cardinal::S => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::N},
                        Cardinal::N => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::S},
                        Cardinal::W => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::E}
                        Cardinal::E => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::W}
                    }
                } 
                true => {
                    match car.from {
                        Cardinal::S  => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::W},
                        Cardinal::N => {width = CAR_LENGTH; height = CAR_WIDTH; dir = Cardinal::E},
                        Cardinal::W => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::S},
                        Cardinal::E => {width = CAR_WIDTH; height = CAR_LENGTH; dir = Cardinal::N}
                    }
                }
            }
        }
                
        }   
    return (width, height, dir)
}
