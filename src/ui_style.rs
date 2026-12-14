use macroquad::{ ui::*, prelude::*};

const FONT_BYTES : &[u8] = include_bytes!("font/press-start-2p-latin-400-normal.ttf");

fn load_font() -> Option<Font>{
    match load_ttf_font_from_bytes(FONT_BYTES){
        Ok(font) => Some(font),
        Err(e) => {
            eprintln!("No se pudo cargar la fuente {e}");
            None
        }
    }
}

fn bordered_box(fill: Color, border: Color, thickness: u16) -> Image {
    let size = thickness * 2 + 2;

    let mut img = Image::gen_image_color(size, size, fill);

    for y in 0..size {
        for x in 0..size {
            if x < thickness || y < thickness || x >= size - thickness || y >= size - thickness {
                img.set_pixel(x as u32, y as u32, border);
            }
        }
    }
    img
}

pub fn ui_skin() -> Skin {

    let color_fill = Color::from_hex(0x16115E);
    let color_border = Color::from_hex(0x3730AA);

    let font = load_font().unwrap();

    let label_style = root_ui()
    .style_builder()
    .with_font(&font)
    .unwrap()
    .text_color(Color::from_rgba(180, 180, 120, 255))
    .font_size(30)
    .build();

    let window_style = root_ui()
    .style_builder()
    .background(bordered_box(color_fill, color_border, 9))
    .background_margin(RectOffset::new(20.0, 20.0, 10.0, 10.0))
    .margin(RectOffset::new(-20.0, -30.0, 0.0, 0.0))
    .build();

    let button_style = root_ui()
    .style_builder()
    .color(BLUE)
    .background_margin(RectOffset::new(37.0, 37.0, 5.0, 5.0))
    .margin(RectOffset::new(10.0, 10.0, 0.0, 0.0))
    .with_font(&font)
    .unwrap()
    .text_color(Color::from_rgba(180, 180, 100, 255))
    .font_size(30)
    .build();

    return Skin {
        window_style,
        button_style,
        label_style,
        ..root_ui().default_skin()
    }
}
