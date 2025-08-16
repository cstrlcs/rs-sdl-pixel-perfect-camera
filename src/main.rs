extern crate sdl2;
extern crate stb_image;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;
use sdl2::render::{Texture, TextureCreator};
use sdl2::video::WindowContext;

struct Camera<'a> {
    target: Texture<'a>,
    width: u32,
    height: u32,
    x: f32,
    y: f32,
}

struct Sprite<'a> {
    texture: Texture<'a>,
    width: u32,
    height: u32,
    x: f32,
    y: f32,
}

fn make_camera(texture_creator: &TextureCreator<WindowContext>) -> Camera {
    let width = 320;
    let height = 180;

    let mut target = texture_creator
        .create_texture_target(PixelFormatEnum::RGBA32, width, height)
        .unwrap();

    target.set_blend_mode(sdl2::render::BlendMode::Blend);

    Camera {
        target,
        width,
        height,
        x: 0.0,
        y: 0.0,
    }
}

fn make_sprite(texture_creator: &TextureCreator<WindowContext>) -> Sprite {
    let loaded_surface: sdl2::surface::Surface<'_> =
        sdl2::surface::Surface::load_bmp(std::path::Path::new("assets/character.bmp")).unwrap();

    let texture = texture_creator
        .create_texture_from_surface(loaded_surface)
        .unwrap();

    Sprite {
        texture,
        width: 16,
        height: 16,
        x: 0.0,
        y: 0.0,
    }
}

fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    sdl2::hint::set("SDL_HINT_RENDER_BATCHING", "1");

    let window = video_subsystem
        .window("Pixel Perfect", 1280, 720)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window
        .into_canvas()
        .accelerated()
        .present_vsync()
        .build()
        .unwrap();

    let texture_creator = canvas.texture_creator();

    let mut camera = make_camera(&texture_creator);
    let sprite = make_sprite(&texture_creator);

    let mut event_pump = sdl_context.event_pump().unwrap();
    let mut direction = 0.0;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Space),
                    ..
                } => {
                    direction = if direction == 0.0 { 1.0 } else { -direction };
                }
                _ => {}
            }
        }

        camera.x += 1.1238123 * direction;

        canvas
            .with_texture_canvas(&mut camera.target, |texture_canvas| {
                texture_canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0, 0));
                texture_canvas.clear();

                let sprite_rect = Rect::new(
                    (sprite.x - camera.x) as i32,
                    (sprite.y - camera.y) as i32,
                    sprite.width,
                    sprite.height,
                );

                texture_canvas
                    .copy(&sprite.texture, None, Some(sprite_rect))
                    .unwrap();
            })
            .unwrap();

        canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0xFF, 0xFF));
        canvas.clear();

        let scale = (720 / camera.height) as f32;

        let dst = Rect::new(
            0,
            0,
            (camera.width as f32 * scale) as u32,
            (camera.height as f32 * scale) as u32,
        );

        canvas.copy(&camera.target, None, Some(dst)).unwrap();
        canvas.present();
    }
}
