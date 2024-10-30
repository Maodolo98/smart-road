// Import de la fonction `draw` depuis le module `ui`
use ui::draw::*;
use std::time::Duration;
use sdl2::{event::Event, keyboard::Keycode, pixels::Color};
use controller::gamestate::GameState;
use cores::core::*;
use rand::prelude::SliceRandom;



fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let _image_context = sdl2::image::init(sdl2::image::InitFlag::PNG).unwrap();

    let window = video_subsystem
        .window("SMART-ROAD", WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();
    let texture_creator = canvas.texture_creator();

    // Initialize game state
    let mut game_state = GameState::new(&texture_creator).expect("Failed to create game state");

    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        // Handle events
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    repeat: false,
                    ..
                } => {
                    game_state.spawn_vehicle(Direction::West);
                    println!("Spawned vehicle going West!");
                },
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    repeat: false,
                    ..
                } => {
                    game_state.spawn_vehicle(Direction::East);
                    println!("Spawned vehicle going East!");
                },
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    repeat: false,
                    ..
                } => {
                    game_state.spawn_vehicle(Direction::South);
                    println!("Spawned vehicle going South!");
                },
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    repeat: false,
                    ..
                } => {
                    game_state.spawn_vehicle(Direction::North);
                    println!("Spawned vehicle going North!");
                },
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    repeat: false,
                    ..
                } => {
                    let directions = [
                        Direction::North,
                        Direction::South,
                        Direction::East,
                        Direction::West
                    ];
                    let random_direction = directions.choose(&mut rand::thread_rng()).unwrap();
                    game_state.spawn_vehicle(random_direction.clone());
                    println!("Spawned vehicle going {:?}!", random_direction);
                },
                _ => {}
            }
        }

        // Update game state
        game_state.update();

        // Clear screen
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();

        // Draw intersection
        draw(&mut canvas);

        // Draw vehicles
        draw_vehicles(&mut canvas, &game_state).expect("Failed to draw vehicles");

        // Present the frame
        canvas.present();

        // Control frame rate (60 FPS)
        std::thread::sleep(Duration::from_millis(7));
    }
}