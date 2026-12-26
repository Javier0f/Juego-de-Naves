use macroquad::{
    math::*,
    ui::*,
    window::{screen_height, screen_width},
};

pub struct CWindow<'a>{
    id: Id,
    size: Vec2,
    title: Option<&'a str>,
    titlebar: bool,
    movable: bool,
}

impl<'a> CWindow<'a>{
    pub fn new(id: Id, w: f32, h: f32)-> Self{
        Self{id, size: vec2(w, h), title: None, titlebar: true, movable: false}
    }
    pub fn title(mut self, t: &'a str)-> Self {self.title =  Some(t); self}
    pub fn titlebar(mut self, b: bool)-> Self {self.titlebar = b; self}
    pub fn movable(mut self, b: bool)-> Self {self.movable = b; self}

    pub fn show(&self, content: impl FnOnce(&mut Ui)){
        let pos = vec2(
            (screen_width() - self.size.x) / 2.0,
            (screen_height() - self.size.y) / 2.0,
        );

        let mut win = widgets::Window::new(self.id, pos, self.size)
            .titlebar(self.titlebar)
            .movable(self.movable);
        if let Some(t) = self.title{
                win = win.label(t);
        }
        win.ui(&mut *root_ui(), content);
    }
}
