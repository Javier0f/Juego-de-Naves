use hecs::World;
use macroquad::{
    math::*,
    ui::*,
    window::{screen_height, screen_width},
};
use macroquad::ui::widgets::Window;
use crate::entities::{asteroids::*, bullets::*, particles::*, player::*};
use crate::states::game_state::Game;
use crate::config::*;
use crate::collision_system;
use crate::lifebar;

pub fn main_menu(game: &mut Game) {

    let win_size: Vec2= vec2(300.0, 300.0);
    let win_pose: Vec2 = vec2(
        (screen_width() - win_size.x) / 2.0,
        (screen_height() - win_size.y) / 2.0,
    );

    let btn_size = vec2(200.0, 50.0);

    root_ui().window(hash!(), win_pose, win_size, |ui| {

        widgets::Label::new("LAST ONE")
        .size(vec2(300.0, 50.0))
        .position(vec2(0.0, 10.0))
        .ui(ui);

        if widgets::Button::new("Inicio")
            .size(btn_size)
            .position(vec2(50.0, 80.0))
            .ui(ui)
        {
            game.switch(1)
        }

        if widgets::Button::new("Opciones")
            .size(vec2(280.0, 50.0))
            .position(vec2(10.0, 140.0))
            .ui(ui)
            {
                game.switch(5)
            }

        if widgets::Button::new("Salir")
            .size(btn_size)
            .position(vec2(50.0, 200.0))
            .ui(ui)
            {
                game.switch(3)
            }
    });

}

pub fn option_v2(game: &mut Game, conf: &mut Config){
    let win_size: Vec2= vec2(300.0, 300.0);
    let win_pose: Vec2 = vec2(
        (screen_width() - win_size.x) / 2.0,
                              (screen_height() - win_size.y) / 2.0,
    );

    let mut count_enemies: f32 = conf.enemies as f32;

    Window::new(hash!(), win_pose, win_size)
    .label("Opciones")
    .close_button(false)
    .ui(&mut root_ui(), |ui| {

        if widgets::Button::new("<Volver]")
        .size(vec2(145.0, 40.0))
        .position(vec2(0.0, 0.0))
        .ui(ui)
        {
            game.switch(2)
        }

        /*widgets::Label::new("Cantidad enemigos")
        .size(vec2(20.0, 20.0))
        .position(vec2(55.0, 55.0))
        .ui(ui);*/

        widgets::Group::new(hash!(), vec2(290.0, 25.0))
        .position(vec2(5.0, 110.0))
        .ui(ui, |g_ui|{
            let ranger = 0f32..100f32;
            g_ui.slider(hash!(), "Enemigos", ranger.clone(), &mut count_enemies);
            conf.enemies = count_enemies as u8;
        });

            widgets::Checkbox::new(hash!())
            .size(vec2(30.0, 30.0))
            .pos(vec2(25.0, 70.0))
            .label("Particulas")
            .ui(ui, &mut conf.particle);

            /*if widgets::Button::new("[Mostrar]")
                .size(vec2(145.0, 40.0))
                .position(vec2(155.0, 0.0))
                .ui(ui)
                {
                    conf.show()
                }*/
    });
}

pub fn run(game: &mut Game, config: &Config, world: &mut World, particles: &mut ParticlesSystem, cooldown: &mut u8, dt: f32){

    if game.init {
        world.clear();
        add_player(world);
        add_asteroid(world, config.enemies);
        if config.particle {*particles = ParticlesSystem::new(world)}

        game.init = false;
    }

    if config.particle {particles.movement(world, dt)};
    bullets(world, dt, cooldown);
    inputs_player(world, dt);
    render(world);
    movement(world, dt);
    collision_system(world);
    //lifebar(world, game);
}

pub fn end(game: &mut Game, world: &mut World, particlesys: &mut ParticlesSystem, config: &Config) {

    let win_size: Vec2= vec2(300.0, 240.0);
    let win_pose: Vec2 = vec2(
        (screen_width() - win_size.x) / 2.0,
        (screen_height() - win_size.y) / 2.0,
    );

    root_ui().window(hash!(), win_pose, win_size, |ui|{

        widgets::Label::new("Game Over")
        .size(vec2(50.0, 50.0))
        .position(vec2(125.0, 20.0))
        .ui(ui);

        if widgets::Button::new("Reiniciar")
            .size(vec2(280.0, 50.0))
            .position(vec2(10.0, 90.0))
            .ui(ui)
        {
            world.clear();
            add_player(world);
            add_asteroid(world, config.enemies);
            *particlesys = ParticlesSystem::new(world);
            game.init = true;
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
