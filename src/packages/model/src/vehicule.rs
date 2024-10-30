use rand::seq::SliceRandom;
use cores::core::*;


pub struct Vehicle {
    pub id: u32,
    pub position: (f32, f32),
    pub velocity: f32,
    pub direction: Direction,
    pub itinerary: Itinerary,
    pub entry_time: f32,
    pub distance_covered: f32,
    pub is_in_intersection: bool,
}

impl Vehicle {
    pub fn new(id: u32, position: (f32, f32), velocity: f32, direction: Direction, itinerary: Itinerary) -> Self {

        Self {
            id,
            position,
            velocity,
            direction,
            itinerary,
            entry_time: 0.0,
            distance_covered: 0.0,
            is_in_intersection: false,
        }
    }

    pub fn move_vehicle(&mut self) {
        // Ajuster la position en fonction de la direction
        match self.direction {
            Direction::North => self.position.1 += self.velocity,
            Direction::South => self.position.1 -= self.velocity,
            Direction::East => self.position.0 += self.velocity,
            Direction::West => self.position.0 -= self.velocity,
        }
    
        // Vérifier si le véhicule entre dans l'intersection
        if !self.is_in_intersection {
            match (self.direction.clone(), self.position) {
                (Direction::North, (_, y)) if y >= 0.0 => {
                    self.is_in_intersection = true;
                    self.direction = match self.itinerary {
                        Itinerary::Left => Direction::North,
                        Itinerary::Right => Direction::North,
                        Itinerary::Straight => Direction::North,
                    };
                }
                (Direction::South, (_, y)) if y <= 0.0 => {
                    self.is_in_intersection = true;
                    self.direction = match self.itinerary {
                        Itinerary::Left => Direction::South,
                        Itinerary::Right => Direction::South,
                        Itinerary::Straight => Direction::South,
                    };
                }
                (Direction::East, (x, _)) if x >= 0.0 => {
                    self.is_in_intersection = true;
                    self.direction = match self.itinerary {
                        Itinerary::Left => Direction::East,
                        Itinerary::Right => Direction::East,
                        Itinerary::Straight => Direction::East,
                    };
                }
                (Direction::West, (x, _)) if x <= 0.0 => {
                    self.is_in_intersection = true;
                    self.direction = match self.itinerary {
                        Itinerary::Left => Direction::West,
                        Itinerary::Right => Direction::West,
                        Itinerary::Straight => Direction::West,
                    };
                }
                _ => {}
            }
        }
    
        // Mettre à jour la distance parcourue
        self.distance_covered += self.velocity;
    }
    
    // fn enter_intersection(&mut self, current_time: f32) {
    //     self.is_in_intersection = true;
    //     self.entry_time = current_time;
    // }

    // fn get_new_direction(&self) -> Direction {
    //     match (self.direction.clone(), &self.itinerary) {
    //         (Direction::North, Itinerary::Left) => Direction::West,
    //         (Direction::North, Itinerary::Right) => Direction::East,
    //         (Direction::South, Itinerary::Left) => Direction::East,
    //         (Direction::South, Itinerary::Right) => Direction::West,
    //         (Direction::East, Itinerary::Left) => Direction::North,
    //         (Direction::East, Itinerary::Right) => Direction::South,
    //         (Direction::West, Itinerary::Left) => Direction::South,
    //         (Direction::West, Itinerary::Right) => Direction::North,
    //         (dir, Itinerary::Straight) => dir,
    //     }
    // }

    pub fn generate_vehicle(id: u32, direction: Direction) -> Self {
        let velocity = VEHICLE_SPEEDS[1]; // Default to medium speed
        let itinerary = Self::get_random_itinerary();
         let lane_position = *ROAD_LANE_POSITIONS.choose(&mut rand::thread_rng()).unwrap();

        // Set starting position based on direction
        let position = match direction {
            Direction::North => (lane_position, -(WINDOW_HEIGHT as f32)),
            Direction::South => (lane_position, WINDOW_HEIGHT as f32),
            Direction::East => (-(WINDOW_WIDTH as f32), lane_position),
            Direction::West => (WINDOW_WIDTH as f32, lane_position),
        };

        Self::new(id, position, velocity, direction, itinerary)
    }

    pub fn get_random_itinerary() -> Itinerary {
        let itineraries = [
            Itinerary::Left,
            Itinerary::Straight,
            Itinerary::Right,
        ];
        itineraries.choose(&mut rand::thread_rng()).unwrap().clone()
    }

    // pub fn update(&mut self) {
    //     // Update position based on direction and velocity
    //     match self.direction {
    //         Direction::North => self.position.1 -= self.velocity,
    //         Direction::South => self.position.1 += self.velocity,
    //         Direction::East => self.position.0 += self.velocity,
    //         Direction::West => self.position.0 -= self.velocity,
    //     }

    //     // Update distance covered
    //     self.distance_covered += self.velocity;
    // }

    // pub fn is_out_of_bounds(&self) -> bool {
    //     self.position.0 < -(64.0)
    //         || self.position.0 > WINDOW_WIDTH as f32 + 64.0
    //         || self.position.1 < -(64.0)
    //         || self.position.1 > WINDOW_HEIGHT as f32 + 64.0
    // }

    // pub fn get_safe_distance(&self, other: &Vehicle) -> f32 {
    //     let dx = self.position.0 - other.position.0;
    //     let dy = self.position.1 - other.position.1;
    //     (dx * dx + dy * dy).sqrt()
    // }
}