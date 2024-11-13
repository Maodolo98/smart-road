use model::{direction::Cardinal, direction::Direction};
use cores::core::*;
use model::car::*;
use model::intersection::*;
use std::rc::Rc;
use std::cell::RefCell;

// Structure représentant le système de gestion de l'intersection
pub struct System{
    pub area : Rect,  // L'aire de l'intersection, représentée par un rectangle
    pub cars_waiting: Vec<(Rc<RefCell<Vehicule>>, Vec<(usize, usize)>)>, // Liste des voitures en attente de traverser l'intersection
    pub cars_crossing: Vec<(Rc<RefCell<Vehicule>>, Vec<(usize, usize)>)>, // Liste des voitures en train de traverser l'intersection
    pub locked_areas : Vec<Vec<LockedArea>>  // Zones verrouillées de l'intersection pour éviter les collisions
}

impl  System  {
    // Fonction d'initialisation de la structure `System`
    pub fn new() -> Self {
        // Définition des points pour l'aire de l'intersection (Rectangle)
        let a = Point {
            x: (WIDTH / 2 - ROAD_WIDTH / 2),
            y: (HEIGHT / 2 + ROAD_WIDTH / 2),
        };
        let b = Point {
            x: (WIDTH / 2 + ROAD_WIDTH / 2),
            y: (HEIGHT / 2 + ROAD_WIDTH / 2),
        };
        let c = Point {
            x: (WIDTH / 2 + ROAD_WIDTH / 2),
            y: (HEIGHT / 2 - ROAD_WIDTH / 2),
        };
        let d = Point {
            x: (WIDTH / 2 - ROAD_WIDTH / 2),
            y: (HEIGHT / 2 - ROAD_WIDTH / 2),
        };

        // Création du rectangle représentant l'aire de l'intersection
        let area = Rect { a, b, c, d };
        
        // Initialisation des zones verrouillées (en fonction de l'aire de l'intersection)
        let locked_areas = get_locked_area(area.clone());
        
        // Retour de la nouvelle instance de `System`
        System {
            area,
            cars_waiting: Vec::new(),
            cars_crossing: Vec::new(),
            locked_areas, 
        }
    }

    // Méthode pour gérer l'entrée d'une voiture dans l'intersection
    pub fn car_entering(&mut self, car: Rc<RefCell<Vehicule>>) {
        // Récupération des itinéraires (zones) que la voiture doit traverser
        let routes = get_route(car.borrow().from, car.borrow().direction);
        
        // Verrouillage des zones correspondant à l'itinéraire de la voiture
        for route in &routes {
            self.locked_areas[route.0][route.1].add_to_queue(car.borrow().id);
        }
        
        // La voiture ne peut pas encore circuler, elle est mise en attente
        car.borrow_mut().running = false;
        
        // Ajout de la voiture et de ses itinéraires dans la liste des voitures en attente
        self.cars_waiting.push((car, routes));
    }

    // Méthode pour gérer l'intersection à chaque itération du système
    pub fn manage_intersection(&mut self){
        // Mise à jour des zones (verrouillage et file d'attente des voitures)
        self.update_areas();
        
        // Mise à jour de la liste des voitures qui peuvent traverser l'intersection
        self.update_cars();
    }

    // Méthode pour mettre à jour les zones verrouillées
    pub fn update_areas(&mut self){
        // Parcours de toutes les zones de l'intersection
        for row in &mut self.locked_areas {
            for locked_area in row {
                // Mise à jour des files d'attente des zones verrouillées
                locked_area.update_queue( &self.cars_crossing);
            }
        }
    }

    // Méthode pour mettre à jour l'état des voitures en attente
    pub fn update_cars(&mut self){
        // Liste temporaire pour stocker les voitures qui peuvent maintenant traverser
        let mut cars_to_move = Vec::new();
        
        // Vérification de chaque voiture en attente
        for (i, (car, routes)) in self.cars_waiting.iter().enumerate() {
            // Vérification si toutes les zones sur le trajet de la voiture sont disponibles
            if routes.iter().all(|&(x, y)| {
                if let Some((current_car_id, _)) = self.locked_areas[x][y].current_ticket {
                    current_car_id == car.borrow().id // La voiture peut traverser si elle a le ticket pour ces zones
                } else {
                    false // Si la zone est libre, on continue
                }
            }) {
                // Si la voiture peut traverser, on l'ajoute à la liste des voitures à déplacer
                cars_to_move.push(i);
            }
        }

        // Déplacement des voitures qui peuvent traverser de la liste d'attente à la liste de traversée
        for &i in cars_to_move.iter().rev() {
            let (car, routes) = self.cars_waiting.remove(i);
            car.borrow_mut().running = true;
            self.cars_crossing.push((car, routes));
        }
    }
    
    // Méthode pour gérer la sortie d'une voiture de l'intersection
    pub fn car_exiting(&mut self, car: Rc<RefCell<Vehicule>>){
        // Retirer la voiture de la liste des voitures en traversée
        self.cars_crossing.retain(|(c, _)| c.borrow().id != car.borrow().id);
    }
}

// Fonction pour obtenir l'itinéraire de la voiture en fonction de sa direction et de son point de départ
fn get_route(from: Cardinal, direction : Direction) -> Vec<(usize, usize)> {
    match direction {
        Direction::Straight => {  // Si la voiture va tout droit
            match from {
                Cardinal::N => return vec![(3, 0), (2, 0), (1, 0), (0,0)], // Nord
                Cardinal::S => return vec![(0, 3),(1,3),(2,3), (3,3)], // Sud
                Cardinal::W => return vec![(0,0), (0,1), (0,2), (0,3)], // Ouest
                Cardinal::E => return vec![(3,3), (3,2), (3,1), (3,0)]  // Est
            }
        },
        Direction::Left => {  // Si la voiture tourne à gauche
            match from {
                Cardinal::N => return vec![(3,1), (2,1), (1,1), (1,2), (1,3)], // Nord
                Cardinal::S => return  vec![(0,2), (1,2), (2,2), (2,1), (2,0)], // Sud
                Cardinal::W => return vec![(1,0), (1,1), (1,2), (2,2), (3,2)], // Ouest
                Cardinal::E => return vec![(2,3), (2,2), (2,1), (1,1), (0,1)], // Est
            }
        }
        Direction::Right => return vec![] // Pas de trajet défini pour la droite
    }
}
