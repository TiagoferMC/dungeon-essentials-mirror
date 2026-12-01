pub mod enemy;
pub mod player;

macro_rules! define_stats {
    ($($variant:ident => $field:ident),+ $(,)?) => {
        #[derive(Copy, Clone)]
        pub enum Stat {
            $($variant),+
        }

        #[derive(Copy, Clone)]
        pub struct Stats {
            $(pub $field: usize),+
        }

        impl Default for Stats {
            fn default() -> Self {
                Self {
                    $($field: 5),+
                }
            }
        }

        impl Stats {
            pub fn get(&self, stat: Stat) -> usize {
                match stat {
                    $(Stat::$variant => self.$field),+
                }
            }

            pub fn boost(&mut self, stat: Stat, amount: usize) {
                match stat {
                    $(Stat::$variant => self.$field += amount),+
                }
            }
        }
    };
}

define_stats! {
    Strike => strike,
    Nimbleness => nimbleness,
    Vitality => vitality,
    Guts => guts,
    Fortune => fortune,
    Magus => magus,
    Violence => violence,
    Stance => stance,
    Element => element,
    Reflexes => reflexes,
}
