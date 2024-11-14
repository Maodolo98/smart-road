use crate::car::*;
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub a: Point,  // Point supérieur gauche
    pub b: Point,  // Point supérieur droit
    pub c: Point,  // Point inférieur droit
    pub d: Point,  // Point inférieur gauche
}

#[derive(Clone, Debug)]
pub struct LockedArea {
    pub area: Rect,                  // Rectangle représentant la zone
    pub tickets: Vec<usize>,          // File d'attente avec les identifiants des véhicules
    pub current_ticket: Option<(usize, bool)>, // Véhicule actuellement autorisé dans la zone, avec état de passage
}

impl LockedArea {
    // Création d'une nouvelle zone protégée
    fn new(area: Rect) -> Self {
        LockedArea {
            area,
            tickets: vec![],          // Liste vide de tickets initiale
            current_ticket: None,      // Aucun véhicule actuellement dans la zone
        }
    }

    // Mise à jour de la file d'attente et vérification des véhicules dans la zone
    pub fn update_queue(&mut self, cars_crossing: &Vec<(Rc<RefCell<Vehicule>>, Vec<(usize, usize)>)>) {
        // Si la file est vide et qu'aucun véhicule n'est en cours, on ne fait rien
        if self.tickets.is_empty() && self.current_ticket.is_none() {
            return;
        }

        // Gestion de l'état du véhicule actuellement dans la zone protégée
        if let Some((current_car_id, has_passed)) = self.current_ticket {
            // Cherche le véhicule correspondant à l'ID actuel
            if let Some((current_car, _)) = cars_crossing.iter().find(|(car, _)| car.borrow().id == current_car_id) {
                let current_car = current_car.borrow();

                // Si le véhicule a quitté la zone, on le retire de current_ticket
                if !current_car.is_in_intersection(&self.area) && has_passed {
                    self.current_ticket = None;
                } else if current_car.is_in_intersection(&self.area) {
                    // Si le véhicule est dans la zone, on met à jour son état
                    self.current_ticket = Some((current_car_id, true));
                }
            } else {
                // Si un véhicule avec un ID plus petit est dans la file d'attente
                if let Some(&min_id) = self.tickets.iter().min() {
                    if min_id < current_car_id {
                        // On change l'accès à la zone pour ce véhicule avec un ticket prioritaire
                        self.current_ticket = Some((min_id, false));
                        self.tickets.push(current_car_id);
                        self.tickets.retain(|&x| x != min_id);
                    }
                }
            }
        }

        // Si aucun véhicule n'est actuellement dans la zone, on en autorise un
        if self.current_ticket.is_none() {
            self.tickets.sort();  // Trie la file d'attente pour prioriser les ID
            if let Some(car_id) = self.tickets.pop() {
                self.current_ticket = Some((car_id, false));
            }
        }
    }

    // Ajoute un véhicule à la file d'attente pour cette zone
    pub fn add_to_queue(&mut self, car_id: usize) {
        self.tickets.push(car_id);
    }
}

// Génère une grille de zones protégées (LockedArea) dans un rectangle donné
pub fn get_locked_area(rect: Rect) -> Vec<Vec<LockedArea>> {
    const GRID_SIZE: usize = 6;  // Taille de la grille

    let mut areas = vec![vec![]; GRID_SIZE - 2];
    
    // Calcul des dimensions des sous-zones en fonction du rectangle global
    let width = rect.b.x - rect.a.x;
    let height = rect.a.y - rect.c.y;
    
    let sub_width = width / GRID_SIZE as i32;
    let sub_height = height / GRID_SIZE as i32;
    
    for i in 1..GRID_SIZE - 1 {
        let mut row = vec![];
        for j in 1..GRID_SIZE - 1 {
            // Création des points pour un sous-rectangle dans la grille
            let a = Point {
                x: rect.a.x + j as i32 * sub_width,
                y: rect.a.y - i as i32 * sub_height,
            };

            let b = Point { x: a.x + sub_width, y: a.y };
            let c = Point { x: a.x + sub_width, y: a.y - sub_height };
            let d = Point { x: a.x, y: a.y - sub_height };

            // Création de la zone protégée
            let sub_rect = Rect { a, b, c, d };
            let locked_area = LockedArea::new(sub_rect);

            row.push(locked_area);
        }
        areas[i - 1] = row;
    }
    areas
}

// Méthodes de la structure Rect
impl Rect {
    // Vérifie si deux rectangles se chevauchent
    pub fn overlaps(rect1: &Rect, rect2: &Rect) -> bool {
        if rect1.b.x < rect2.a.x || rect2.b.x < rect1.a.x {
            return false;  // Pas de chevauchement horizontal
        }
        if rect1.d.y > rect2.a.y || rect2.d.y > rect1.a.y {
            return false;  // Pas de chevauchement vertical
        }
        true
    }
}
