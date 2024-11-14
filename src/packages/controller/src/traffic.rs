use std::rc::Rc;
use std::cell::RefCell;
use model::car::*;
use crate::system::*;
use model::direction::*;
use cores::core::*;
use super::statistics::Statitics;


pub struct Simulation{
    pub cars: Vec<Rc<RefCell<Vehicule>>>,   // Liste des voitures dans la simulation
    pub nb_cars : usize,                     // Nombre total de voitures
    pub smart_system: System,                // Système de gestion de l'intersection
    frame_count: u32,                        // Compteur d'images pour la simulation
    pub stats : Statitics                    // Statistiques de la simulation
}

impl Simulation {
    // Initialisation de la simulation
    pub fn new() -> Simulation{
        return Simulation{
            nb_cars : 0,                     // Initialisation du nombre de voitures à 0
            cars: vec![],                    // Liste vide pour les voitures
            smart_system: System::new(),     // Création du système de gestion de l'intersection
            frame_count: 0,                  // Initialisation du compteur de frames à 0
            stats : Statitics::new()         // Initialisation des statistiques
        };
    }

    pub fn run(&mut self) {
        self.frame_count += 1;   // Incrémentation du nombre de frames
        self.smart_system.manage_intersection();  // Mise à jour du système de gestion de l'intersection

        // Parcours de chaque voiture dans la simulation
        for car in &self.cars {
            
            car.borrow_mut().run();  // Exécution de la méthode `run` sur chaque voiture
            if car.borrow().is_in_intersection(&self.smart_system.area){
                // Si la voiture est dans l'intersection et n'y était pas avant
                if !car.borrow().was_in_intersection {
                    car.borrow_mut().was_in_intersection = true;

                    // Si la voiture ne vient pas de la droite, on l'ajoute au système
                    if car.borrow().direction != Direction::Right{
                        self.smart_system.car_entering(car.clone())  
                    }   
                }
            } else {
                // Si la voiture sort de l'intersection
                if car.borrow().was_in_intersection && !car.borrow().passed {
                    car.borrow_mut().passed = true;
                    // Si la voiture ne vient pas de la droite, on l'enlève du système
                    if car.borrow().direction != Direction::Right{
                        self.smart_system.car_exiting(car.clone())
                    }
                }
            }
            
            // Calcul des statistiques de la voiture après qu'elle ait quitté l'intersection
            if car.borrow().passed && car.borrow().is_out()  {
                let exiting_time = car.borrow().timestamp.unwrap().elapsed().as_secs() as usize;
                
                // Mise à jour des temps minimum et maximum
                if exiting_time < self.stats.min_time {
                    self.stats.min_time = exiting_time
                }
                if exiting_time > self.stats.max_time {
                    self.stats.max_time = exiting_time
                }
                
                // Calcul de la vitesse et mise à jour des vitesses minimum et maximum
                let velocity = car.borrow().distance as f64 / exiting_time as f64;
                if velocity < self.stats.min_velocity {
                    self.stats.min_velocity = velocity
                }
                if velocity > self.stats.max_velocity {
                    self.stats.max_velocity = velocity
                }
            }
        }

        // Retire les voitures qui ont quitté l'intersection
        self.cars.retain(|car| !(car.borrow().passed && car.borrow().is_out()));
        
        // Vérifie si les voitures respectent la limite de sécurité
        self.check_security_limit();
    }

    // Ajoute une voiture à la simulation, en vérifiant qu'elle ne se trouve pas trop près d'une autre
    pub fn add_car(&mut self, from: Cardinal) {
        let new_car = Rc::new(RefCell::new(Vehicule::new(from, self.nb_cars)));
        self.nb_cars += 1;  // Incrémente le nombre de voitures
        self.stats.max_number_of_vehicules += 1;

        // Vérifie si la nouvelle voiture est trop proche d'une voiture existante
        for car in &self.cars {
            if new_car.borrow().distance(&car.borrow()) < SECURITY_LIMIT {
                return;
            }
        }

        // Ajoute la nouvelle voiture à la simulation
        self.cars.push(new_car);
    }

    // Vérifie si les voitures respectent la limite de sécurité en termes de distance
    pub fn check_security_limit(&self) {
        // Parcours toutes les voitures dans la simulation
        for i in 0..self.cars.len() {
            let mut car = self.cars[i].borrow_mut();

            // Si la voiture est dans l'intersection, on passe à la suivante
            if car.is_in_intersection(&self.smart_system.area) {
                continue;
            }

            let current_pos = car.pos;
            let next_pos = car.get_run_pos();
            let mut should_stop = false;

            // Compare la position de chaque voiture avec les autres pour vérifier la distance de sécurité
            for j in 0..i {
                // Ignore les comparaisons avec la même voiture, voitures dans des directions différentes ou venant de sources différentes
                if i == j || car.direction != self.cars[j].borrow().direction || car.from != self.cars[j].borrow().from {
                    continue;
                }

                let other_car = self.cars[j].borrow();
                let next_distance = Vehicule::distance_from_pos(next_pos, other_car.pos);
                let current_distance = Vehicule::distance_from_pos(current_pos, other_car.pos);

                // Si la voiture est trop proche de l'autre, elle doit s'arrêter
                if next_distance < SECURITY_LIMIT * 2 && next_distance < current_distance * 2 {
                    should_stop = true;
                    break;
                }
            }

            // Mise à jour de l'état de la voiture (en cours de fonctionnement ou arrêtée)
            car.running = !should_stop;
        }
    }
}
