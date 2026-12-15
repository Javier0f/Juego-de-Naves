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

    let win_size: Vec2= vec2(300.0, 240.0);
    let win_pose: Vec2 = vec2(
        (screen_width() - win_size.x) / 2.0,
        (screen_height() - win_size.y) / 2.0,
    );

    let btn_size = vec2(200.0, 50.0);

    root_ui().window(hash!(), win_pose, win_size, |ui| {

        widgets::Label::new("LAST ONE")
        .size(vec2(300.0, 50.0))
        .position(vec2(0.0, -30.0))
        .ui(ui);

        if widgets::Button::new("Inicio")
            .size(btn_size)
            .position(vec2(50.0, 30.0))
            .ui(ui)
        {
            game.switch(1)
        }

        if widgets::Button::new("Opciones")
            .size(vec2(280.0, 50.0))
            .position(vec2(10.0, 90.0))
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

    let win_size: Vec2= vec2(300.0, 240.0);
    let win_pose: Vec2 = vec2(
        (screen_width() - win_size.x) / 2.0,
        (screen_height() - win_size.y) / 2.0,
    );

    root_ui().window(hash!(), win_pose, win_size, |ui|{

        widgets::Label::new("Game Over")
        .size(vec2(200.0, 50.0))
        .position(vec2(50.0, -10.0))
        .ui(ui);

        if widgets::Button::new("Reiniciar")
            .size(vec2(280.0, 50.0))
            .position(vec2(10.0, 90.0))
            .ui(ui)
        {
            world.clear();
            add_player(world);
            add_asteroid(world, 30);
            *particlesys = ParticlesSystem::new(world);
            game.switch(2)
        }

        if widgets::Button::new("Salir")
            .size(vec2(160.0, 50.0))
            .position(vec2(65.0, 150.0))
            .ui(ui)
        {
            game.switch(3)
        }
    });
}
