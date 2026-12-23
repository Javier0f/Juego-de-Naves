pub enum GameState {
    RUN,
    END,
    MENU,
    OPTION,
    QUIT,
}

pub struct Game {
    pub state: GameState,
    pub init: bool,
}

impl Game {
    pub fn new() -> Game {
        Game {
            state: GameState::MENU,
            init: true,
        }
    }

    pub fn switch(&mut self, state: u8) {
        match state {
            1 => self.state = GameState::RUN,
            2 => self.state = GameState::MENU,
            3 => self.state = GameState::QUIT,
            4 => self.state = GameState::END,
            5 => self.state = GameState::OPTION,
            _ => println!("state not found"),
        }
    }
}
