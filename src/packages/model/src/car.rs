use cores::core::*;
use crate::{intersection::*,direction::Cardinal, direction::Direction};
use std::time::Instant;

// La structure Vehicule représente une voiture dans la simulation. Elle contient des informations
// comme l'identifiant, la direction, la vitesse, la position, le point de virage, et divers états.
#[derive(Debug, PartialEq, PartialOrd, Copy, Clone)]
pub struct Vehicule {
    pub id: usize,                     // Identifiant unique du véhicule
    pub from: Cardinal,                // Cardinal d'origine du véhicule (N, S, E, W)
    pub to: Cardinal,                  // Cardinal de destination
    pub direction: Direction,          // Direction souhaitée (droite, gauche, tout droit)
    pub speed: i32,                    // Vitesse actuelle du véhicule
    pub pos: (i32, i32),               // Position actuelle (x, y) du véhicule
    pub turning_point: (i32, i32),     // Point de virage pour changer de direction
    pub running: bool,                 // Indicateur si le véhicule est en mouvement
    pub turned: bool,                  // Indicateur si le véhicule a tourné
    pub passed: bool,                  // Indicateur si le véhicule a traversé l'intersection
    pub was_in_intersection: bool,     // Indicateur si le véhicule était dans l'intersection
    pub color: u8,                     // Couleur du véhicule (représentée par un nombre)
    pub timestamp: Option<Instant>,    // Temps du démarrage du véhicule
    pub distance: i32,                 // Distance parcourue par le véhicule
}

impl Vehicule {
    // Méthode pour créer un nouveau véhicule, en initialisant la position, la direction,
    // la vitesse, et d'autres attributs basés sur le point d'origine et l'ID du véhicule.
    pub fn new(from: Cardinal, id: usize) -> Vehicule {
        let pos: (i32, i32);
        let pos_x: i32;
        let pos_y: i32;

        let turning_point: (i32, i32);
        let turn_x: i32;
        let turn_y: i32;

        let direction = Direction::random();  // Choisit une direction aléatoire pour le véhicule
        let cardinal_to: Cardinal;

        // Initialise la position de départ, le point de virage, et la direction de destination
        // en fonction de l'origine (from) et de la direction (direction).
        match from {
            Cardinal::N => {
                match direction {
                    Direction::Right => {
                        pos_x = WIDTH/2 - (ROAD_WIDTH/12)*5;
                        cardinal_to = Cardinal::W;          
                        turn_y= HEIGHT/2 - (ROAD_WIDTH/12)*5;
                    },
                    Direction::Straight => {
                        pos_x = WIDTH/2 - (ROAD_WIDTH/12)*3;
                        cardinal_to = Cardinal::S;
                        turn_y = HEIGHT/2 -(ROAD_WIDTH/12)*3;
                    },
                    Direction::Left => {
                        pos_x= WIDTH/2 - ROAD_WIDTH/12;
                        cardinal_to = Cardinal::E;
                        turn_y = HEIGHT/2 + ROAD_WIDTH / 12;
                    }
                }

                pos_y = - CAR_LENGTH / 2;
                turn_x = pos_x;              
            }
            Cardinal::S => {
                match direction {
                    Direction::Right => {
                        pos_x= WIDTH/2 + (ROAD_WIDTH/12)*5;
                        cardinal_to = Cardinal::E;
                        turn_y = HEIGHT/2 + (ROAD_WIDTH/12)*5;
                    }
                    Direction::Straight => {
                        pos_x = WIDTH/2 + (ROAD_WIDTH/12)*3;
                        cardinal_to = Cardinal::N;
                        turn_y = HEIGHT/2 + (ROAD_WIDTH/12)*3;
                    }
                    Direction::Left => {
                        pos_x = WIDTH/2 + ROAD_WIDTH/12;
                        cardinal_to= Cardinal::W;
                        turn_y = HEIGHT/2 - ROAD_WIDTH / 12;
                    }
                }
                pos_y = HEIGHT + CAR_LENGTH / 2;
                turn_x = pos_x;            
                
            }
            Cardinal::W => {
                match direction {
                    Direction::Right => {
                        pos_y= HEIGHT/2 + (ROAD_WIDTH/12)*5;
                        cardinal_to = Cardinal::S;
                        turn_x = WIDTH/2 - (ROAD_WIDTH/12)*5;
                    }
                    Direction::Straight => {
                        pos_y= HEIGHT/2 + (ROAD_WIDTH/12)*3;
                        cardinal_to = Cardinal::E;
                        turn_x = WIDTH/2 - (ROAD_WIDTH/12)*3;
                    }
                    Direction::Left =>  {
                        pos_y= HEIGHT/2 + ROAD_WIDTH / 12;
                        cardinal_to = Cardinal::N;
                        turn_x = WIDTH/2 + ROAD_WIDTH/12;
                    }
                }
                pos_x= - CAR_LENGTH / 2;
                turn_y = pos_y;
            }
            Cardinal::E => {
                match direction{
                    Direction::Right => {
                        pos_y = HEIGHT/2 - (ROAD_WIDTH/12)*5;
                        cardinal_to = Cardinal::N;
                        turn_x = WIDTH/2 + (ROAD_WIDTH/12)*5;
                    }
                    Direction::Straight => {
                        pos_y= HEIGHT/2 -(ROAD_WIDTH/12)*3;
                        cardinal_to = Cardinal::W;
                        turn_x = WIDTH/2 + (ROAD_WIDTH/12)*3;
                    }
                    Direction::Left =>  {
                        pos_y= HEIGHT/2 - ROAD_WIDTH / 12;
                        cardinal_to = Cardinal::S;
                        turn_x = WIDTH/2 - ROAD_WIDTH/12;
                    }
                }
                pos_x= WIDTH + CAR_LENGTH/2;
                turn_y = pos_y;
            }
        }

        pos = (pos_x, pos_y);
        turning_point = (turn_x, turn_y);

        let color: u8;
        let speed: i32;
        
        // Attribue une couleur et une vitesse au véhicule selon la direction choisie.
        match direction {
            Direction::Right => { speed = SPEED_SLOW; color = 1 }
            Direction::Left => { speed = SPEED_FAST; color = 2 }
            Direction::Straight => { speed = SPEED_MEDIUM; color = 3}
        }

        return Vehicule {
            id,
            from,
            to: cardinal_to,
            direction,
            speed,
            pos,
            turning_point,
            running: true,
            was_in_intersection: false,
            passed: false,
            turned: Cardinal::opposite(from, cardinal_to),
            color,
            timestamp: Some(Instant::now()),
            distance: 0,
        };
    }

    // Calcule la distance entre le véhicule actuel et un autre véhicule
    pub fn distance(&self, car: &Vehicule) -> i32 {
        Vehicule::distance_from_pos(self.pos, car.pos)
    }

    // Calcule la distance entre deux positions en tenant compte de la longueur de la voiture
    pub fn distance_from_pos(v1: (i32, i32), v2: (i32, i32)) -> i32 {
        std::cmp::max((v1.0 - v2.0).abs(), (v1.1 - v2.1).abs()) - CAR_LENGTH
    }

    // Fait avancer le véhicule en mettant à jour sa position en fonction de sa vitesse et direction
    pub fn run(&mut self) {
        if !self.running {
            return;
        }
        self.distance += self.speed;

        // Met à jour la position du véhicule en fonction de sa direction (avant ou après le virage)
        if self.turned {
            match self.to {
                Cardinal::N => { self.pos.1 -= self.speed;}
                Cardinal::S => { self.pos.1 += self.speed;}
                Cardinal::W => { self.pos.0 -= self.speed;}
                Cardinal::E => { self.pos.0 += self.speed;}
            }
        } else {
            match self.from {
                Cardinal::N => { self.pos.1 += self.speed;}
                Cardinal::S => { self.pos.1 -= self.speed;}
                Cardinal::W => { self.pos.0 += self.speed;}
                Cardinal::E => { self.pos.0 -= self.speed;}
            }
        }
        
        self.check_turned();  // Vérifie si le véhicule a atteint le point de virage
    }

    // Vérifie si le véhicule a atteint son point de virage et met à jour son état
    fn check_turned(&mut self) {
        if self.turned {
            return;
        }

        if self.from == Cardinal::N || self.from == Cardinal::S {
            let y_threshold: i32 = self.turning_point.1;
            if (self.from == Cardinal::N && self.pos.1 >= y_threshold)
                || (self.from == Cardinal::S && self.pos.1 <= y_threshold)
            {
                self.pos.1 = y_threshold;
                self.turned = true;
            }
            return;
        }

        let x_threshold: i32 = self.turning_point.0;
        if (self.from == Cardinal::W && self.pos.0 >= x_threshold)
            || (self.from == Cardinal::E && self.pos.0 <= x_threshold)
        {
            self.pos.0 = x_threshold;
            self.turned = true;
        }
    }

    // Vérifie si le véhicule est sorti de l'intersection
    pub fn is_out(&self) -> bool {
        match self.to {
            Cardinal::N => self.pos.1 <= -CAR_LENGTH / 2,
            Cardinal::S => self.pos.1 >= HEIGHT + CAR_LENGTH / 2,
            Cardinal::W => self.pos.0 <= -CAR_LENGTH / 2,
            Cardinal::E => self.pos.0 >= WIDTH + CAR_LENGTH / 2,
        }
    }

    // Obtient un rectangle représentant la position du véhicule
    pub fn get_rect(&self) -> Rect {
        Rect {
            a: Point { x: self.pos.0 - CAR_WIDTH / 2, y: self.pos.1 + CAR_LENGTH / 2,},
            b: Point { x: self.pos.0 + CAR_WIDTH / 2, y: self.pos.1 + CAR_LENGTH / 2,},
            c: Point { x: self.pos.0 + CAR_WIDTH / 2, y: self.pos.1 - CAR_LENGTH / 2,},
            d: Point { x: self.pos.0 - CAR_WIDTH / 2, y: self.pos.1 - CAR_LENGTH / 2,},
        }
    }

    // Vérifie si le véhicule est dans l'intersection en utilisant la méthode de superposition de rectangles
    pub fn is_in_intersection(&self, rect: &Rect) -> bool {
        let car_rect = self.get_rect();
        Rect::overlaps(&car_rect, rect)
    }

    // Obtient la position après le prochain déplacement sans modifier la position actuelle
    pub fn get_run_pos(&self) -> (i32, i32) {
        let mut run_car = self.clone();
        run_car.run();
        return run_car.pos;
    }
}
