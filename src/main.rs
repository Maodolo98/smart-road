// Import de la fonction `draw` depuis le module `ui`
use ui::draw::{draw, WINDOW_WIDTH, WINDOW_HEIGHT};
use std::time::Duration;
use sdl2::{event::Event, keyboard::Keycode, pixels::Color};


fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("SMART-ROAD", WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();

    // Couleur de fond : noir
    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();
    canvas.present();

    // Dessiner l'intersection à 3 voies avec des bordures
    draw(&mut canvas);

    // Gestion des événements pour garder la fenêtre ouverte
    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        // Gérer les événements (ex : appuyer sur une touche ou fermer la fenêtre)
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running, // Quitter la boucle si l'utilisateur ferme la fenêtre ou appuie sur "Échap"
                _ => {}
            }
        }
        // Dormir un court instant pour économiser les ressources CPU
        std::thread::sleep(Duration::from_millis(100));
    }
}

