


pub struct Config{
    pub particle: bool,
    pub enemies: u8,
}

impl Config{
    pub fn new() -> Config{
        Config{
            particle: true,
            enemies: 30
        }
    }

    pub fn _show(&self){
        println!("{:#?}", self.enemies);
        println!("{:#?}", self.particle);
    }
}
