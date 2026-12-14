use bevy::camera::Viewport;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};

// everything is visible (Letterboxing), 
// keeping defined aspect ratio, 
// resolution is adapted to big screens 
pub struct FixedAspectRatioPlugin {
    pub aspect_ratio: f32,
}

impl FixedAspectRatioPlugin {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            aspect_ratio: width / height,
        }
    }
}

impl Plugin for FixedAspectRatioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(TargetAspectRatio(self.aspect_ratio))
            .insert_resource(ClearColor(Color::BLACK))
            .add_systems(Update, update_camera_viewport);
    }
}

/// Interne Resource, um das Ziel-Seitenverhältnis im System auszulesen.
#[derive(Resource)]
struct TargetAspectRatio(f32);

fn update_camera_viewport(
    target_ratio: Res<TargetAspectRatio>,
    mut resize_events: MessageReader<WindowResized>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    mut camera_query: Query<&mut Camera, With<Camera3d>>,
) {
    // Responds to both window resizing and newly spawned cameras
    let resized = resize_events.read().last().is_some();
    if !resized && !camera_query.iter().any(|c| c.viewport.is_none()) {
        return;
    }

    let Ok(window) = window_query.single() else { return };
    let Ok(mut camera) = camera_query.single_mut() else { return };

    let win_w = window.physical_width() as f32;
    let win_h = window.physical_height() as f32;

    if win_w <= 0.0 || win_h <= 0.0 {
        return;
    }

    let window_aspect = win_w / win_h;

    let (vp_w, vp_h, vp_x, vp_y) = if window_aspect > target_ratio.0 {
        let w = win_h * target_ratio.0;
        let x = (win_w - w) * 0.5;
        (w, win_h, x, 0.0)
    } else {
        let h = win_w / target_ratio.0;
        let y = (win_h - h) * 0.5;
        (win_w, h, 0.0, y)
    };

    camera.viewport = Some(Viewport {
        physical_position: UVec2::new(vp_x.round() as u32, vp_y.round() as u32),
        physical_size: UVec2::new(vp_w.round().max(1.0) as u32, vp_h.round().max(1.0) as u32),
        ..default()
    });
}
