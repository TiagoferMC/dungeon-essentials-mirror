pub mod character;
pub mod items;
pub mod types;

use common::raylib::prelude::*;

pub use character::{enemy::*, player::*, *};
pub use items::*;

use derive_more::Display;
use enum_derived::Rand;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub enum BattleStatus {
    #[default]
    PlayerTurn,
    EnemyTurn,
    PlayerWin,
    EnemyWin,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BattleState {
    pub status: BattleStatus,
    pub player: Player,
    pub enemy: Enemy,
    pub actions: Vec<String>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct State {
    pub battle_state: BattleState,
}

#[unsafe(no_mangle)]
pub extern "C" fn init_state() -> *mut () {
    let enemy: Enemy = Enemy::dragon();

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

    let player: Player = Player {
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

    let state = State { battle_state };

    Box::into_raw(Box::new(state)) as *mut ()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn serialize_state(ptr: *mut ()) -> *mut Vec<u8> {
    let state = unsafe { &*(ptr as *const State) };
    let bytes = serde_json::to_vec(state).unwrap_or_default();
    Box::into_raw(Box::new(bytes))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn drop_state(ptr: *mut ()) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr as *mut State)) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn deserialize_state(bytes_ptr: *mut Vec<u8>) -> *mut () {
    let bytes = unsafe { Box::from_raw(bytes_ptr) };
    match serde_json::from_slice::<State>(&bytes) {
        Ok(state) => {
            println!("Migrated State cleanly!");
            Box::into_raw(Box::new(state)) as *mut ()
        }
        Err(e) => {
            eprintln!(
                "State schema changed ({e}), resetting to init_state()..."
            );
            init_state()
        }
    }
}

pub fn push_if_not_max<T>(vec: &mut Vec<T>, item: T, max: usize) {
    if vec.len() < max {
        vec.push(item);
    }
}

#[derive(Rand, Display, Copy, Clone, Serialize, Deserialize, Default)]
pub enum Command {
    // Primary
    #[default]
    Rush,
    Use,
    Dodge,
    Light,
    Medium,
    Heavy,
    Fan,
    Parry,
    Block,

    // Secondary
    Safe,
    Wait,
    Sneak,
    Kick,
    Jab,
    Trick,
    Aim,
    Grab,
    Cast,
}

pub fn get_commands(input: &str) -> Option<Vec<Command>> {
    let mut commands: Vec<Command> = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            'R' => commands.push(Command::Rush),
            'D' => commands.push(Command::Dodge),
            'L' => commands.push(Command::Light),
            'M' => commands.push(Command::Medium),
            'H' => commands.push(Command::Heavy),
            'F' => commands.push(Command::Fan),
            'P' => commands.push(Command::Parry),
            'B' => commands.push(Command::Block),

            'U' => {
                if let Some(next_ch) = chars.next() {
                    match next_ch {
                        'R' => commands.push(Command::Safe),
                        'U' => commands.push(Command::Wait),
                        'D' => commands.push(Command::Sneak),
                        'L' => commands.push(Command::Kick),
                        'M' => commands.push(Command::Jab),
                        'H' => commands.push(Command::Trick),
                        'F' => commands.push(Command::Aim),
                        'P' => commands.push(Command::Grab),
                        'B' => commands.push(Command::Cast),

                        _ => return None,
                    }
                }
            }

            _ => return None,
        }
    }

    Some(commands)
}

pub fn get_damage(player: &Player) -> usize {
    if let Holdable::Weapon(weapon) = player.inventory.main_hand.unwrap() {
        weapon.base_damage
    } else {
        0
    }
}

// trait DrawInside {
//
// }
//
// impl DrawInside for Rectangle {
//
// }

macro_rules! make_keyboard_keys {
    ($key:expr; $vec:expr; $max:expr; $($i:ident),* $(,)?) => {
        paste::paste! {
            match $key {
                $(KeyboardKey::[<KEY_ $i>] => {
                    let i = stringify!($i);
                    push_if_not_max(&mut $vec, i.to_owned(), *$max);
                })*

                KeyboardKey::KEY_BACKSPACE => {
                    $vec.pop();
                }

                // Testing
                KeyboardKey::KEY_EQUAL => {
                    *$max += 1;
                }
                KeyboardKey::KEY_MINUS => {
                    if *$max > 1 {
                        *$max -= 1;
                    }
                }

                _ => ()
            }
        }
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn render_battle(d: &mut RaylibDrawHandle, ptr: *mut ()) {
    let state = unsafe { &mut *(ptr as *mut State) };

    let window_width = d.get_screen_width() as f32;
    let window_height = d.get_screen_height() as f32;

    d.clear_background(Color::BLACK);

    let padding = 0.0;
    let battle_area = Rectangle::new(
        0.0 + padding,
        0.0 + padding,
        window_width - padding - padding,
        window_height * 2.0 / 3.0 - padding - padding,
    );
    d.draw_rectangle_rec(battle_area, Color::BEIGE);

    let input_area = Rectangle::new(
        battle_area.x,
        battle_area.height,
        battle_area.width,
        window_height - battle_area.height,
    );
    d.draw_rectangle_rec(input_area, Color::BLACK);

    let max_actions = &mut state.battle_state.player.max_actions;
    if let Some(key) = d.get_key_pressed() {
        make_keyboard_keys!(key;
                            state.battle_state.actions;
                            max_actions;
                            R, U, D, L, M, H, F, P, B)
    }

    let blank = "_";
    let num_blanks: usize = state.battle_state.player.max_actions
        - state.battle_state.actions.len();
    let mut blanks = vec![blank].repeat(num_blanks);
    let mut actions: Vec<&str> = state
        .battle_state
        .actions
        .iter()
        .map(|str| &**str)
        .collect();
    actions.append(&mut blanks);

    let text: String = actions.join(" ");

    let font_size: i32 = 30;
    let text_width: f32 = d.measure_text(&text, font_size) as f32;

    let padding: f32 = (input_area.width - text_width) / 2.0;

    d.draw_text(
        &text,
        padding as i32,
        battle_area.height as i32 + input_area.height as i32 / 2,
        font_size,
        Color::WHITE,
    );
}
