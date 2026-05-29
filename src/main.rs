use std::time::{Duration, Instant};

use sdl2::event::Event;
use sdl2::pixels::Color;
use sdl2::render::{Canvas};
use sdl2::video::{Window, WindowContext};

fn main() {
    let sdl_context = sdl2::init().unwrap();

    let video_subsystem = sdl_context.video().unwrap();

    let mut window = video_subsystem
        .window("Hello world", 300, 300)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().accelerated().build().unwrap();

    let mut event_pump = sdl_context.event_pump().unwrap();

    let mut done = false;

    let mut last_time = Instant::now();
    let mut delta: f32 = 0.0;

    while !done {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => done = true,
                _ => {}
            }
        }

        canvas.set_draw_color(Color::BLACK);

        canvas.clear();

        canvas.present();
        
        let now: Instant = Instant::now();

        delta = now.duration_since(last_time).as_secs_f32();

        last_time = Instant::now();
        

    }
}
