//! What reaches the screen. Needs a GPU adapter (a software one is enough).

use nullui_core::{Color, DrawCmd, Point, Rect, Scene, TextStyle};
use nullui_render::Renderer;
use nullui_text::TextEngine;

const WIDTH: u32 = 128;

/// Renders `commands` at one pixel per point and returns RGBA rows.
fn draw(commands: Vec<DrawCmd>) -> Vec<u8> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: WIDTH,
            height: WIDTH,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut renderer = Renderer::new(&device, format);
    let view = target.create_view(&Default::default());
    renderer.render(
        &device,
        &queue,
        &mut TextEngine::new(),
        &Scene { commands },
        1.0,
        (WIDTH, WIDTH),
        &view,
    );
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(WIDTH * WIDTH * 4),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(WIDTH * 4),
                rows_per_image: None,
            },
        },
        target.size(),
    );
    queue.submit([encoder.finish()]);
    buffer.map_async(wgpu::MapMode::Read, .., |result| result.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    buffer.get_mapped_range(..).unwrap().to_vec()
}

fn at(pixels: &[u8], x: u32, y: u32) -> [u8; 3] {
    let index = ((y * WIDTH + x) * 4) as usize;
    [pixels[index], pixels[index + 1], pixels[index + 2]]
}

fn fill(x: f32, width: f32, hex: u32, radius: f32) -> DrawCmd {
    DrawCmd::Fill {
        rect: Rect::new(x, 0.0, width, WIDTH as f32),
        radius,
        color: Color::hex(hex),
    }
}

fn glass(blur: f32, refraction: f32) -> DrawCmd {
    DrawCmd::Glass {
        rect: Rect::new(24.0, 24.0, 80.0, 80.0),
        radius: 24.0,
        blur,
        refraction,
        tint: Color::hex(0xff_ffff).alpha(0.0),
    }
}

#[test]
fn fills_keep_their_color_and_round_their_corners() {
    let pixels = draw(vec![fill(0.0, 128.0, 0x33_66_99, 40.0)]);
    assert_eq!(at(&pixels, 64, 64), [0x33, 0x66, 0x99]);
    assert_eq!(at(&pixels, 1, 1), [0, 0, 0]);
}

#[test]
fn a_rounded_clip_cuts_what_follows_and_ends_at_the_pop() {
    let pixels = draw(vec![
        DrawCmd::PushClip {
            rect: Rect::new(32.0, 32.0, 64.0, 64.0),
            radius: 32.0,
        },
        fill(0.0, 128.0, 0xff_ffff, 0.0),
        DrawCmd::PopClip,
        fill(0.0, 8.0, 0x00_ff00, 0.0),
    ]);
    assert_eq!(at(&pixels, 64, 64), [255, 255, 255]);
    assert_eq!(at(&pixels, 34, 34), [0, 0, 0]);
    assert_eq!(at(&pixels, 4, 4), [0, 255, 0]);
}

#[test]
fn a_shadow_falls_outside_its_shape_only() {
    let pixels = draw(vec![
        fill(0.0, 128.0, 0xff_ffff, 0.0),
        DrawCmd::Shadow {
            rect: Rect::new(40.0, 40.0, 48.0, 48.0),
            radius: 8.0,
            blur: 12.0,
            offset: Point { x: 0.0, y: 8.0 },
            color: Color::hex(0),
        },
    ]);
    assert_eq!(at(&pixels, 64, 64), [255, 255, 255]);
    assert!(at(&pixels, 64, 92)[0] < 180);
    assert_eq!(at(&pixels, 2, 2), [255, 255, 255]);
}

#[test]
fn glass_blurs_what_is_behind_it_and_nothing_else() {
    let pixels = draw(vec![
        fill(0.0, 64.0, 0x00_0000, 0.0),
        fill(64.0, 64.0, 0xff_ffff, 0.0),
        glass(24.0, 0.0),
    ]);
    let inside = at(&pixels, 60, 64)[0];
    assert!((40..215).contains(&inside), "{inside}");
    assert_eq!(at(&pixels, 60, 8), [0, 0, 0]);
    assert_eq!(at(&pixels, 68, 120), [255, 255, 255]);
}

#[test]
fn refraction_bends_the_backdrop_near_the_edge() {
    let stripe = |refraction| {
        draw(vec![
            fill(0.0, 128.0, 0x00_0000, 0.0),
            fill(40.0, 6.0, 0xff_ffff, 0.0),
            glass(0.0, refraction),
        ])
    };
    let (flat, bent) = (stripe(0.0), stripe(1.0));
    let row = |pixels: &[u8]| (24..50).map(|x| at(pixels, x, 64)[1]).collect::<Vec<_>>();
    assert_ne!(row(&flat), row(&bent));
}

#[test]
fn text_is_drawn_in_its_color_and_clipped() {
    let text = DrawCmd::Text {
        rect: Rect::new(4.0, 40.0, 120.0, 40.0),
        text: "سلام HIG".into(),
        style: TextStyle {
            size: 28.0,
            line_height: 36.0,
            weight: 700,
        },
        color: Color::hex(0xff_0000),
    };
    let red = |pixels: &[u8]| pixels.chunks(4).filter(|p| p[0] > 200 && p[1] < 40).count();
    assert!(red(&draw(vec![text.clone()])) > 100);
    let hidden = draw(vec![
        DrawCmd::PushClip {
            rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            radius: 0.0,
        },
        text,
        DrawCmd::PopClip,
    ]);
    assert_eq!(red(&hidden), 0);
}
