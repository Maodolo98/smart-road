extern crate sdl2;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use cores::core::*;
use controller::gamestate::*;

// use model::vehicle::*;

const LANE_WIDTH: u32 = 40; // Largeur de chaque voie
const BORDER_WIDTH: u32 = 1; // Largeur de la bordure
const LINE_WIDTH: u32 = 1; // Largeur des lignes blanches

pub fn draw(canvas: &mut sdl2::render::Canvas<sdl2::video::Window>) {
    // Couleur de la route (gris foncé)
    canvas.set_draw_color(Color::RGB(50, 50, 50));

    // Dessiner les voies horizontales (3 vers la gauche, 3 vers la droite)
    let horizontal_road_top = Rect::new(
        0,
        (WINDOW_HEIGHT / 2 - 3 * LANE_WIDTH) as i32,
        WINDOW_WIDTH,
        LANE_WIDTH * 3,
    );
    canvas.fill_rect(horizontal_road_top).unwrap();

    let horizontal_road_bottom =
        Rect::new(0, (WINDOW_HEIGHT / 2) as i32, WINDOW_WIDTH, LANE_WIDTH * 3);
    canvas.fill_rect(horizontal_road_bottom).unwrap();

    // Dessiner les voies verticales (3 vers le haut, 3 vers le bas)
    let vertical_road_left = Rect::new(
        (WINDOW_WIDTH / 2 - 3 * LANE_WIDTH) as i32,
        0,
        LANE_WIDTH * 3,
        WINDOW_HEIGHT,
    );
    canvas.fill_rect(vertical_road_left).unwrap();

    let vertical_road_right =
        Rect::new((WINDOW_WIDTH / 2) as i32, 0, LANE_WIDTH * 3, WINDOW_HEIGHT);
    canvas.fill_rect(vertical_road_right).unwrap();

    // Couleur des bordures (jaune)
    canvas.set_draw_color(Color::RGB(255, 255, 255));

    // Dessiner les bordures des voies horizontales
    let horizontal_border_top = Rect::new(
        0,
        (WINDOW_HEIGHT / 2 - 3 * LANE_WIDTH) as i32,
        WINDOW_WIDTH,
        BORDER_WIDTH,
    );
    canvas.fill_rect(horizontal_border_top).unwrap();

    let horizontal_border_bottom = Rect::new(
        0,
        (WINDOW_HEIGHT / 2 + 3 * LANE_WIDTH) as i32,
        WINDOW_WIDTH,
        BORDER_WIDTH,
    );
    canvas.fill_rect(horizontal_border_bottom).unwrap();

    // Dessiner les bordures des voies verticales
    let vertical_border_left = Rect::new(
        (WINDOW_WIDTH / 2 - 3 * LANE_WIDTH) as i32,
        0,
        BORDER_WIDTH,
        WINDOW_HEIGHT,
    );
    canvas.fill_rect(vertical_border_left).unwrap();

    let vertical_border_right = Rect::new(
        (WINDOW_WIDTH / 2 + 3 * LANE_WIDTH) as i32,
        0,
        BORDER_WIDTH,
        WINDOW_HEIGHT,
    );
    canvas.fill_rect(vertical_border_right).unwrap();

    // Dessiner les lignes horizontales à l'intérieur des bordures jaunes
    let line_length = WINDOW_WIDTH;
    for i in 1..3 {
        let y_top = (WINDOW_HEIGHT / 2 - i * LANE_WIDTH) as i32;
        let y_bottom = (WINDOW_HEIGHT / 2 + i * LANE_WIDTH) as i32;
        let line_top = Rect::new(BORDER_WIDTH as i32, y_top, line_length, LINE_WIDTH);
        let line_bottom = Rect::new(BORDER_WIDTH as i32, y_bottom, line_length, LINE_WIDTH);
        canvas.fill_rect(line_top).unwrap();
        canvas.fill_rect(line_bottom).unwrap();
    }

    // Dessiner les lignes verticales à l'intérieur des bordures jaunes
    let line_height = WINDOW_HEIGHT;
    for i in 1..3 {
        let x_left = (WINDOW_WIDTH / 2 - i * LANE_WIDTH) as i32;
        let x_right = (WINDOW_WIDTH / 2 + i * LANE_WIDTH) as i32;
        let line_left = Rect::new(x_left, BORDER_WIDTH as i32, LINE_WIDTH, line_height);
        let line_right = Rect::new(x_right, BORDER_WIDTH as i32, LINE_WIDTH, line_height);
        canvas.fill_rect(line_left).unwrap();
        canvas.fill_rect(line_right).unwrap();
    }
    // Couleur du rectangle au milieu (bleu)
    canvas.set_draw_color(Color::RGB(50, 50, 50));

    // Dimensions du rectangle au centre
    let center_rect_width = 242;
    let center_rect_height = 242;

    // Calculer les coordonnées pour centrer le rectangle
    let center_x = (WINDOW_WIDTH / 2 - center_rect_width / 2) as i32;
    let center_y = (WINDOW_HEIGHT / 2 - center_rect_height / 2) as i32;

    // Créer le rectangle au centre
    let center_rect = Rect::new(center_x, center_y, center_rect_width, center_rect_height);

    // Dessiner le rectangle au centre
    canvas.fill_rect(center_rect).unwrap();
    // Couleur des lignes (blanc)
    canvas.set_draw_color(Color::RGB(255, 255, 255));

    // Dessiner une ligne horizontale segmentée au milieu
    let segment_length = 20;
    let gap_length = 10;
    let total_length = WINDOW_WIDTH - (2 * BORDER_WIDTH);

    let mut x_position = BORDER_WIDTH as i32;
    while x_position < total_length as i32 {
        let middle_horizontal_line_segment = Rect::new(
            x_position,
            (WINDOW_HEIGHT / 2 - LINE_WIDTH / 2) as i32, // Centré verticalement
            segment_length,
            LINE_WIDTH,
        );
        canvas.fill_rect(middle_horizontal_line_segment).unwrap();
        x_position += (segment_length as i32) + (gap_length as i32);
    }

    // Dessiner une ligne verticale segmentée au milieu
    let total_height = WINDOW_HEIGHT - (2 * BORDER_WIDTH);

    let mut y_position = BORDER_WIDTH as i32;
    while y_position < total_height as i32 {
        let middle_vertical_line_segment = Rect::new(
            (WINDOW_WIDTH / 2 - LINE_WIDTH / 2) as i32, // Centré horizontalement
            y_position,
            LINE_WIDTH,
            segment_length,
        );
        canvas.fill_rect(middle_vertical_line_segment).unwrap();
        y_position += (segment_length as i32) + (gap_length as i32);
    }
    
    // Ajouter les bordures de fin pour les extrémités de route (haut, bas, gauche, droite)
    let end_border_width = LANE_WIDTH * 3;
    
    let top_end_border = Rect::new(
        ((WINDOW_WIDTH / 2 ) - (LANE_WIDTH * 3)) as i32,
        ((WINDOW_HEIGHT / 2) - (LANE_WIDTH * 3)) as i32,
        end_border_width,
        BORDER_WIDTH,
    );
    canvas.fill_rect(top_end_border).unwrap();

    let bottom_end_border = Rect::new(
        (WINDOW_WIDTH / 2) as i32,
        ((WINDOW_HEIGHT / 2 ) + (LANE_WIDTH*3)) as i32,
        end_border_width,
        BORDER_WIDTH,
    );
    canvas.fill_rect(bottom_end_border).unwrap();

    let left_end_border = Rect::new(
        ((WINDOW_WIDTH / 2 ) - LANE_WIDTH * 3 )as i32,
        (WINDOW_HEIGHT / 2) as i32,
        BORDER_WIDTH,
        end_border_width,
    );
    canvas.fill_rect(left_end_border).unwrap();

    let right_end_border = Rect::new(
        ((WINDOW_WIDTH / 2 ) + (LANE_WIDTH * 3)) as i32,
        ((WINDOW_HEIGHT / 2 ) - (LANE_WIDTH * 3) ) as i32,
        BORDER_WIDTH,
        end_border_width,
    );
    canvas.fill_rect(right_end_border).unwrap();


    // Mettre à jour l'écran
    canvas.present();
}


pub fn draw_vehicles<'r>(
    canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
    game_state: &GameState<'r>,
) -> Result<(), String> {
    // Parcourt chaque véhicule dans l'état du jeu
    for vehicle in &game_state.vehicles {
        // Obtient la texture du véhicule correspondant à sa direction actuelle
        let texture = game_state.vehicle_textures.get(&vehicle.direction).unwrap();

        // Calcule le décalage de voie en fonction de l'itinéraire du véhicule
        let lane_offset = match (vehicle.direction.clone(), &vehicle.itinerary) {
            // Véhicules se dirigeant vers le nord (du bas vers le haut)
            (Direction::North, Itinerary::Left) =>  ((WINDOW_WIDTH / 2) - (LANE_WIDTH * 3) + 4) as f32,
            (Direction::North, Itinerary::Straight) =>  ((WINDOW_WIDTH / 2) - (LANE_WIDTH * 2) + 4) as f32,// voie du milieu
            (Direction::North, Itinerary::Right) => ((WINDOW_WIDTH / 2) - (LANE_WIDTH) + 4 )  as f32, // voie la plus à droite

            // Véhicules se dirigeant vers le sud (du haut vers le bas)
            (Direction::South, Itinerary::Left) => ((WINDOW_WIDTH / 2) + 4 ) as f32,
            (Direction::South, Itinerary::Straight) => ((WINDOW_WIDTH / 2) + (LANE_WIDTH) + 4 ) as f32, // voie du milieu
            (Direction::South, Itinerary::Right) => ((WINDOW_WIDTH / 2) + (LANE_WIDTH * 2 ) + 4 ) as f32, // voie la plus à droite

            // Véhicules se dirigeant vers l'est (de gauche à droite)
            (Direction::East, Itinerary::Left) => ((WINDOW_HEIGHT / 2 ) + 4 ) as f32, // voie du haut
            (Direction::East, Itinerary::Straight) => ((WINDOW_HEIGHT / 2 ) + (LANE_WIDTH) + 4 ) as f32,
            (Direction::East, Itinerary::Right) => ((WINDOW_HEIGHT / 2 ) + (LANE_WIDTH * 2) + 4 ) as f32,

            // Véhicules se dirigeant vers l'ouest (de droite à gauche)
            (Direction::West, Itinerary::Left) => (((WINDOW_HEIGHT / 2 )  - LANE_WIDTH )+ 4) as f32, // voie du haut
            (Direction::West, Itinerary::Straight) => ((WINDOW_HEIGHT / 2 ) - (LANE_WIDTH * 2) + 4 ) as f32,
            (Direction::West, Itinerary::Right) => ((WINDOW_HEIGHT / 2 ) - (LANE_WIDTH * 3) + 4 ) as f32,
        };

        // Convertit la position du véhicule en coordonnées d'écran avec les ajustements de voies
        let (screen_x, screen_y) = match vehicle.direction {
            // Pour les directions Nord et Sud, applique le décalage de voie sur x (axe horizontal)
            Direction::North | Direction::South => {
                let x = lane_offset;
                let y = vehicle.position.1;
                (x as i32, y as i32)
            }
            // Pour les directions Est et Ouest, applique le décalage de voie sur y (axe vertical)
            Direction::East | Direction::West => {
                let x = vehicle.position.0;
                let y = lane_offset;
                (x as i32, y as i32)
            }
        };

        // Crée un rectangle pour dessiner le véhicule à la position calculée
        let vehicle_rect = Rect::new(screen_x, screen_y, VEHICLE_WIDTH, VEHICLE_HEIGHT);

        // Dessine la texture du véhicule sur le canvas à la position spécifiée
        canvas.copy(texture, None, vehicle_rect)?;
    }
    Ok(())
}
