//! Scene-to-GPU planning, without a GPU.

use nullui_core::{Color, DrawCmd, Rect, Scene};
use nullui_render::{MAX_CLIPS, Step, blur_plan, plan};

fn fill() -> DrawCmd {
    DrawCmd::Fill {
        rect: Rect::new(1.0, 2.0, 3.0, 4.0),
        radius: 1.0,
        color: Color::hex(0xff_0000),
    }
}

fn clip() -> DrawCmd {
    DrawCmd::PushClip {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        radius: 2.0,
    }
}

#[test]
fn neighbouring_fills_share_a_run_and_scale_to_pixels() {
    let scene = Scene {
        commands: vec![fill(), fill()],
    };
    let plan = plan(&scene, 2.0);
    assert_eq!(plan.steps, [Step::Shapes(0..2)]);
    assert_eq!(plan.instances[0].rect, [2.0, 4.0, 6.0, 8.0]);
}

#[test]
fn clips_nest_and_pop() {
    let scene = Scene {
        commands: vec![
            clip(),
            clip(),
            fill(),
            DrawCmd::PopClip,
            fill(),
            DrawCmd::PopClip,
            fill(),
        ],
    };
    let plan = plan(&scene, 1.0);
    let used: Vec<_> = plan.instances.iter().map(|quad| quad.extra[0]).collect();
    assert_eq!(used, [2.0, 1.0, 0.0]);
    assert_eq!(plan.clips[5][1], 1.0);
}

#[test]
fn too_many_clips_stay_in_bounds() {
    let mut commands = vec![clip(); MAX_CLIPS + 5];
    commands.push(fill());
    let plan = plan(&Scene { commands }, 1.0);
    assert_eq!(plan.clips.len(), MAX_CLIPS * 2);
    assert!((plan.instances[0].extra[0] as usize) < MAX_CLIPS);
}

#[test]
fn wide_blurs_work_on_smaller_images() {
    assert_eq!(blur_plan(2.0), (0, 2.0));
    let (level, rest) = blur_plan(48.0);
    assert!(level >= 3 && rest <= 4.0);
}
