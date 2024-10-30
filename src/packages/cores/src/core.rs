
#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Itinerary {
    Left,
    Straight,
    Right,
}

pub const VEHICLE_SPEEDS: [f32; 3] = [1.0, 2.0, 3.0]; // Three different speeds
//pub const SAFETY_DISTANCE: f32 = 10.0; // Minimum distance between vehicles
pub const ROAD_LANE_POSITIONS: [f32; 3] = [-30.0, 0.0, 30.0];


pub const WINDOW_WIDTH: u32 = 600;
pub const WINDOW_HEIGHT: u32 = 600;

