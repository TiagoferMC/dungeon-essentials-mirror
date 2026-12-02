use serde::{Deserialize, Serialize};

use crate::{character::Stat, types::Effect::Heal};

pub enum DamageTypes {
    Physical(PhysicalType),
    Elemental(ElementalType),
}

#[derive(Copy, Clone, Serialize, Deserialize, Default)]
pub enum PhysicalType {
    #[default]
    Slashing,
    Piercing,
    Crushing,
}

#[derive(Copy, Clone, Serialize, Deserialize, Default)]
pub enum ElementalType {
    #[default]
    Magical,
    Flaming,
    Holy,
    Toxic,
    BloodLetting,
    Freezing,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub enum Effect {
    Heal(usize),
    Boost(Stat, usize),
}

impl Default for Effect {
    fn default() -> Self {
        Heal(10)
    }
}
