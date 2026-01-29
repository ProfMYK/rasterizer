use imgui::{Context, FontSource};
use raylib::prelude::*;
use raylib_imgui_rs::Renderer;

mod math;

use math::Vec2;

use crate::math::testing;

fn main() {
    testing();
    // let w = 800;
    // let h = 600;
    //
    // let screen_size = 128;
    // let mut screen: Vec<Vec<Color>> = vec![vec![Color::BLUE; screen_size]; screen_size];
    //
    // let (mut rl, thread) = raylib::init()
    //     .title("Rasterizer")
    //     .size(w, h)
    //     .build();
    //
    // rl.set_target_fps(60);
    //
    // let mut imgui = Context::create();
    // imgui.fonts().add_font(&[FontSource::DefaultFontData { config: None }]);
    //
    // let mut renderer = Renderer::create(&mut imgui, &mut rl, &thread);
    //
    // for x in 0..screen_size {
    //     for y in 0..screen_size {
    //         let r = x as f32 / (screen_size - 1) as f32 * 255.0;
    //         let g = y as f32 / (screen_size - 1) as f32 * 255.0;
    //         screen[x][y] = Color::new(r as u8, g as u8, 0, 255);
    //     }
    // }
    //
    // while !rl.window_should_close() {
    //     renderer.update(&mut imgui, &mut rl);
    //
    //     {
    //         let ui = imgui.new_frame();
    //         // ui.text("This is a simple text");
    //         // ui.button("And this is a simple button");
    //     }
    //
    //     {
    //         let mut d = rl.begin_drawing(&thread);
    //         d.clear_background(Color::get_color(0x181818FF));
    //
    //         for (x, row) in screen.iter().enumerate() {
    //             for (y, color) in row.iter().enumerate() {
    //                 d.draw_pixel((w as i32 / 2 - screen_size as i32 / 2) + x as i32, (h as i32 / 2 + screen_size as i32 / 2) - y as i32, color);
    //             }
    //         }
    //
    //         renderer.render(&mut imgui, &mut d);
    //     }
    // }
}
