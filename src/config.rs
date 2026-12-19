


pub struct Config{
    pub particle: bool,
    enemies: u8,
}

impl Config{
    pub fn new() -> Config{
        Config{
            particle: true,
            enemies: 30
        }
    }

    pub fn get_enemies(&self) -> u8 {
        self.enemies
    }

    pub fn get_particle(&self) -> bool{
        self.particle
    }

    pub fn set_enemies(&mut self, num: u8){
        self.enemies = num;
    }

    pub fn set_particle(&mut self, cond: bool){
        self.particle = cond
    }

    pub fn show(&self){
        println!("{:#?}", self.enemies);
        println!("{:#?}", self.particle);
    }
}
