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
    use common::*;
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

    pub fn manual_reload() {
        match loader().write().unwrap().update() {
            Ok(true) => println!("Reloaded `lib`!"),
            Ok(false) => println!("No new build of `lib` found."),
            Err(e) => eprintln!("Reload failed: {e}"),
        }
    }

    pub fn render_battle(d: &mut RaylibDrawHandle, state: &mut State) {
        let guard = loader().read().unwrap();
        let func = unsafe {
            guard.get_symbol::<fn(&mut RaylibDrawHandle, &mut State)>(
                b"render_battle\0",
            )
        }
        .expect("Missing `render_battle` symbol");
        func(d, state);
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
    let factor: i32 = 80;
    let (mut rl, thread) = start_game_window(factor);
    rl.set_target_fps(60);

    let mut enemy: Enemy = Enemy::dragon();

    let sword: Holdable = Holdable::Weapon(Weapon {
        base_damage: 100,
        stat_scaling: (Stat::Strike, 50),
        hard_damage: 2,
        climb: 4,
        max_level: 6,
        ..Default::default()
    });

    let inventory: Inventory = Inventory {
        main_hand: Some(sword),
        ..Default::default()
    };

    let mut player: Player = Player {
        name: "Adventurer".to_string(),
        level: 1,
        class: Class::Hero,
        health: 10000,
        charge: 1000,
        essence: 1000,
        inventory,
        stats: Stats::default(),
        max_actions: 3,
    };

    let battle_state = BattleState {
        status: BattleStatus::PlayerTurn,
        player,
        enemy,
        actions: Vec::new(),
    };

    let mut state = State { battle_state };

    while !rl.window_should_close() {
        #[cfg(feature = "reload")]
        if rl.is_key_pressed(KeyboardKey::KEY_F5) {
            dungeon_essentials_lib::manual_reload();
        }

        let mut d = rl.begin_drawing(&thread);
        dungeon_essentials_lib::render_battle(&mut d, &mut state);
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
