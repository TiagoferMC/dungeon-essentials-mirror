#[cfg(feature = "reload")]
use lib as _;

#[cfg(feature = "reload")]
#[hot_lib_reloader::hot_module(
    dylib = "lib",
    lib_dir = "target/debug",
    file_watch_debounce = 999_999_999 // Disables automatic reload on file save
)]
mod dungeon_essentials_lib {
    use common::raylib::prelude::*;
    use hot_lib_reloader::LibReloader;
    use std::sync::{OnceLock, RwLock};

    static LOADER: OnceLock<RwLock<LibReloader>> = OnceLock::new();

    fn loader() -> &'static RwLock<LibReloader> {
        LOADER.get_or_init(|| {
            RwLock::new(
                LibReloader::new("target/debug", "lib", None, None)
                    .expect("Failed to load `lib`"),
            )
        })
    }

    pub fn init_state() -> *mut () {
        let guard = loader().read().unwrap();
        let f = unsafe {
            guard.get_symbol::<extern "C" fn() -> *mut ()>(b"init_state\0")
        }
        .unwrap();
        f()
    }

    pub fn manual_reload(state_ptr: &mut *mut ()) {
        let mut guard = loader().write().unwrap();

        let bytes_ptr = unsafe {
            let ser = guard
                .get_symbol::<unsafe extern "C" fn(*mut ()) -> *mut Vec<u8>>(
                    b"serialize_state\0",
                )
                .unwrap();
            let drop_fn = guard
                .get_symbol::<unsafe extern "C" fn(*mut ())>(b"drop_state\0")
                .unwrap();
            let b = ser(*state_ptr);
            drop_fn(*state_ptr);
            b
        };

        match guard.update() {
            Ok(true) => println!("Reloaded `lib`!"),
            Ok(false) => {
                println!("No new build found (re-deserialized current build).")
            }
            Err(e) => eprintln!("Reload failed: {e}"),
        }

        unsafe {
            let deser = guard
                .get_symbol::<unsafe extern "C" fn(*mut Vec<u8>) -> *mut ()>(
                    b"deserialize_state\0",
                )
                .unwrap();
            *state_ptr = deser(bytes_ptr);
        }
    }

    pub fn render_battle(d: &mut RaylibDrawHandle, state_ptr: *mut ()) {
        let guard = loader().read().unwrap();
        let f = unsafe {
            guard.get_symbol::<unsafe extern "C" fn(&mut RaylibDrawHandle, *mut ())>(
                b"render_battle\0",
            )
        }
        .unwrap();
        unsafe {
            f(d, state_ptr);
        }
    }
}

#[cfg(not(feature = "reload"))]
use lib as dungeon_essentials_lib;

use common::raylib::prelude::*;
use common::*;

fn start_game_window(factor: i32) -> (RaylibHandle, RaylibThread) {
    raylib::init()
        .title("Dungeon Essentials")
        .size(factor * 16, factor * 9)
        .resizable()
        .always_run()
        .build()
}

fn main() {
    let mut state_ptr = dungeon_essentials_lib::init_state();

    let factor: i32 = 80;
    let (mut rl, thread) = start_game_window(factor);
    rl.set_target_fps(60);

    while !rl.window_should_close() {
        #[cfg(feature = "reload")]
        if rl.is_key_pressed(KeyboardKey::KEY_F5) {
            dungeon_essentials_lib::manual_reload(&mut state_ptr);
        }

        let mut d = rl.begin_drawing(&thread);
        dungeon_essentials_lib::render_battle(&mut d, state_ptr);
    }

    //     println!(
    //         "Player: {}, Class: {}, Level: {}",
    //         player.name, player.class, player.level
    //     );
    //     println!("Enemy: {}", enemy.kind);

    // 'battle: loop {
    //     println!(
    //         "{}/{} - {}% - {}",
    //         player
    //             .inventory
    //             .main_hand
    //             .unwrap()
    //             .get_durability()
    //             .unwrap(),
    //         player
    //             .inventory
    //             .main_hand
    //             .unwrap()
    //             .get_max_durability()
    //             .unwrap(),
    //         player
    //             .inventory
    //             .main_hand
    //             .unwrap()
    //             .get_durability_percent()
    //             .unwrap(),
    //         player
    //             .inventory
    //             .main_hand
    //             .unwrap()
    //             .get_durability_status()
    //             .unwrap()
    //     );

    //     println!("Player: {} HP", player.health);
    //     println!("Enemy: {} HP", enemy.health);

    //     let mut line: String = String::new();
    //     std::io::stdin()
    //         .lock()
    //         .read_line(&mut line)
    //         .expect("What The Fuck");
    //     let input: &String = &line.trim().to_uppercase();

    //     if input.len() > input_window_size {
    //         println!(
    //             "Input too large. You only have {} slots",
    //             input_window_size
    //         );
    //         continue;
    //     }

    //     let commands: Option<Vec<Command>> = get_commands(input);
    //     if commands.is_none() {
    //         println!("Invalid Command Sequence");
    //         continue;
    //     }

    //     for command in commands.unwrap() {
    //         match command {
    //             Command::Light | Command::Medium | Command::Heavy => {
    //                 player.attack(&mut enemy, command)
    //             }
    //             _ => (),
    //         }

    //         if let Some(weapon) = player.get_weapon_mut() {
    //             weapon.take_damage(50);
    //         }

    //         if enemy.health == 0 {
    //             println!("You Win!");
    //             break 'battle;
    //         }
    //     }

    //     // Enemy attack
    //     for _ in 0..input_window_size {
    //         let favored: bool = rand::random_bool(80.0 / 100.0);
    //         let command: Command = if favored {
    //             let mut rng = rand::rng();
    //             *enemy.favored_commands.choose(&mut rng).unwrap()
    //         } else {
    //             Command::rand()
    //         };

    //         println!("Enemy Command: {command}");
    //         enemy.attack(&mut player, command);
    //     }

    //     if player.health == 0 {
    //         println!("You died...");
    //         break 'battle;
    //     }
    // }
}
