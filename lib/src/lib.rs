pub mod character;
pub mod items;

use common::raylib::prelude::*;
use common::*;

macro_rules! make_keyboard_keys {
    ($key:expr; $vec:expr; $max:expr; $($i:ident),* $(,)?) => {
        paste::paste! {
            match $key {
                $(KeyboardKey::[<KEY_ $i>] => {
                    push_if_not_max(&mut $vec, stringify!($i), *$max);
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
pub fn render_battle(d: &mut RaylibDrawHandle, state: &mut State) {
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
    let blank = "_";

    if let Some(key) = d.get_key_pressed() {
        make_keyboard_keys!(key; state.battle_state.actions; max_actions; R, U, D, L, M, H, F, P, B)
    }

    let mut text = String::new();
    for i in 0..state.battle_state.player.max_actions {
        if let Some(action) = state.battle_state.actions.get(i) {
            text.push_str(action);
        } else {
            text.push_str(blank);
        }

        if i != state.battle_state.player.max_actions - 1 {
            text.push_str(" ");
        }
    }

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

    d.draw_circle(
        window_width as i32 / 2,
        window_height as i32 / 2,
        50.0,
        Color::PINK,
    );
}
