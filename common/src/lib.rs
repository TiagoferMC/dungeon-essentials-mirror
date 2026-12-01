pub mod character;
pub mod items;
pub mod types;

pub use character::{enemy::*, player::*, *};
pub use items::*;

pub use derive_more::Display;
pub use enum_derived::Rand;
pub use raylib;

pub enum BattleStatus {
    PlayerTurn,
    EnemyTurn,
    PlayerWin,
    EnemyWin,
}

pub struct BattleState {
    pub status: BattleStatus,
    pub player: Player,
    pub enemy: Enemy,
    pub actions: Vec<&'static str>,
}

pub struct State {
    pub battle_state: BattleState,
}

pub fn push_if_not_max<T>(vec: &mut Vec<T>, item: T, max: usize) {
    if vec.len() < max {
        vec.push(item);
    }
}

#[derive(Rand, Display, Copy, Clone)]
pub enum Command {
    // Primary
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
//
