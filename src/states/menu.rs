use hecs::World;
use macroquad::{
    color::*,
    math::*,
    text::*,
    ui::*,
    window::{screen_height, screen_width},
};

use crate::entitys::{asteroids::*, particles::*, player::*};
use crate::states::game_state::Game;

pub fn main_menu(game: &mut Game) {
    draw_text(
        "Inicio",
        screen_width(),
        screen_height(),
        100.0,
        BLUE,
    );

    let win_size = vec2(300.0, 240.0);
    let win_pos = vec2(
        (screen_width() - win_size.x) / 2.0,
        (screen_height() - win_size.y) / 2.0,
    );

    root_ui().window(hash!(), win_pos, win_size, |ui| {
        let btn_size = vec2(200.0, 50.0);

        if widgets::Button::new("Inicio")
            .size(btn_size)
            .position(vec2(50.0, 30.0))
            .ui(ui)
        {
            game.switch(1)
        }

        if widgets::Button::new("Opciones")
            .size(btn_size)
            .position(vec2(50.0, 90.0))
            .ui(ui)
            {
                game.switch(1)
            }

        if widgets::Button::new("Salir")
            .size(btn_size)
            .position(vec2(50.0, 150.0))
            .ui(ui)
            {
                game.switch(3)
            }
    });

}

pub fn end(game: &mut Game, world: &mut World, particlesys: &mut ParticlesSystem) {
    let mid_window = vec2(screen_width() / 2.0, screen_height() / 2.0);

    draw_text(
        "Game Over",
        screen_width(),
        screen_height() * 0.9,
        100.0,
        RED,
    );

    if root_ui().button(mid_window, "[Restart]") {
        world.clear();
        add_player(world);
        add_asteroid(world, 30);
        *particlesys = ParticlesSystem::new(world);
        game.switch(2)
    }
}
