use std::f32::consts::PI;

mod aspect_ratio;

use aspect_ratio::FixedAspectRatioPlugin;
use bevy::window::WindowResolution;
use bevy::{color::palettes::tailwind::*, prelude::*};

use bevy::color::palettes::css::GOLD;
use bevy::color::palettes::css::HOT_PINK;
use bevy::color::palettes::css::SILVER;

mod relativity;

use relativity::Flight;
use relativity::SpaceTime;
use relativity::TickMode;
use relativity::inverse_lorentz_transform;

const WIDTH_WINDOW_PIXEL: u32 = 1280;
const HIGHT_WINDOW_PIXEL: u32 = 720;

const X_DIAGRAM: f32 = 0.0;
const Y_DIAGRAM_TO_MODE_SYSTEM: f32 = 1.0;
const Y_DIAGRAM_TO_STAR: f32 = -4.0;
const Z_DIAGRAM: f32 = 2.0;

const X_FLIGHT_DIAGRAM: f32 = -8.2;
const Y_FLIGHT_DIAGRAM: f32 = -4.8;

const SCALE_DIAGRAM: f32 = 0.065;

const Z_ANIMATION: f32 = 1.5;

const Y_ANIMATION: f32 = 0.0;

const X_ANIMATION_EARTH: f32 = -3.9;
const X_ANIMATION_SPACESHIP: f32 = X_ANIMATION_EARTH + 2.3;

const Y_BUTTONS: f32 = Y_ANIMATION + 3.0;

const RADIUS_EARTH: f32 = 0.3;
const RADIUS_STAR: f32 = 0.2;

const OFFSET_TEXT: f32 = 0.3;

/// State of the Application
#[derive(Resource, Default)]
struct Simulation {
    flight: Flight,
    tick_number: usize,
}

/// Timer for Flight, interpreted as local Time (tau) in TickMode system
#[derive(Resource)]
struct Clock(Timer);

fn main() {
    App::new()
        // MeshPickingPlugin is not a default plugin
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Relativistic Flight to Proxima Centauri".into(),
                    resolution: WindowResolution::new(WIDTH_WINDOW_PIXEL, HIGHT_WINDOW_PIXEL),
                    resizable: true,
                    ..default()
                }),
                ..default()
            }),
            MeshPickingPlugin,
        ))
        .add_plugins(FixedAspectRatioPlugin::new(
            WIDTH_WINDOW_PIXEL as f32,
            HIGHT_WINDOW_PIXEL as f32,
        ))
        .init_resource::<Simulation>()
        .insert_resource(Clock(Timer::from_seconds(
            0.02, // time between clock ticks
            TimerMode::Repeating,
        )))
        .add_systems(Startup, setup_scene)
        .add_systems(
            Update,
            (
                update_simulation,
                update_gizmos,
                update_earth,
                update_spaceship,
                update_spin_animation,
                update_star,
                update_flame,
                update_animation,
            ),
        )
        .run();
}

/// marker component for controls (e. g. buttons)
#[derive(Component)]
struct Shape;

#[derive(Clone, Copy, PartialEq)]
enum AnimationObject {
    Earthman,
    Spaceman,
}

enum AnimationPart {
    Pompom,
    Cap,
    CapBottom,
    Hair,
    Head,
    Beard,
}

#[derive(Component)]
struct AnimationShape {
    object: AnimationObject,
    part: AnimationPart,
}

/// marker component for flight objects (e. g. earth, spaceship, traces)
#[derive(Component)]
struct FlightObject;

#[derive(Component)]
struct Earth;

#[derive(Component)]
struct Star;

#[derive(Component)]
struct Spaceship {
    last_phase: usize, // store phase index in order to check if a new phase has just started
}

#[derive(Component)]
struct Flame;

// added to Spaceship in glide phase with rotation
#[derive(Component)]
struct SpinAnimation {
    start_rotation: Quat,
    timer: Timer,
    target_angle: f32, // PI for 180°
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Set up the materials.
    let white_matl = materials.add(Color::WHITE);
    let hover_matl = materials.add(Color::from(CYAN_300));
    let pressed_matl = materials.add(Color::from(YELLOW_300));

    // buttons
    commands
        .spawn((
            Mesh3d(meshes.add(Extrusion::new(Triangle2d::default(), 0.1))),
            MeshMaterial3d(white_matl.clone()),
            Transform::from_xyz(X_ANIMATION_EARTH - 0.2, Y_BUTTONS, Z_ANIMATION)
                .with_rotation(Quat::from_rotation_z(-PI / 2.))
                .with_scale(Vec3::new(0.5, 0.5, 1.)),
            Shape,
        ))
        .observe(update_material_on::<PointerOver>(hover_matl.clone()))
        .observe(update_material_on::<PointerOut>(white_matl.clone()))
        .observe(update_material_on::<PointerPress>(pressed_matl.clone()))
        .observe(start_flight_earth);

    commands
        .spawn((
            Mesh3d(meshes.add(Extrusion::new(Triangle2d::default(), 0.1))),
            MeshMaterial3d(white_matl.clone()),
            Transform::from_xyz(X_ANIMATION_SPACESHIP - 0.2, Y_BUTTONS, Z_ANIMATION)
                .with_rotation(Quat::from_rotation_z(-PI / 2.))
                .with_scale(Vec3::new(0.5, 0.5, 1.)),
            Shape,
        ))
        .observe(update_material_on::<PointerOver>(hover_matl.clone()))
        .observe(update_material_on::<PointerOut>(white_matl.clone()))
        .observe(update_material_on::<PointerPress>(pressed_matl.clone()))
        .observe(start_flight_spaceship);

    // Light
    commands.spawn((
        PointLight {
            shadow_maps_enabled: true,
            intensity: 1_000_000.,
            range: 100.0,
            shadow_depth_bias: 0.2,
            ..default()
        },
        Transform::from_xyz(8.0, 0.0, 8.0),
    ));

    commands.spawn((
        PointLight {
            shadow_maps_enabled: true,
            intensity: 10_000_000.,
            range: 100.0,
            shadow_depth_bias: 0.2,
            ..default()
        },
        Transform::from_xyz(-5.0, 4.0, 8.0),
    ));

    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0., 0., 14.0).looking_at(Vec3::new(0., 0., 0.), Vec3::Y),
    ));

    // Instructions
    /*commands.spawn((
        Text::new("Start a flight to Proxima Centauri from the Earth's or from Spaceship's perspective"),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
    ));*/
}

/// Returns an observer that updates the entity's material to the one specified.
fn update_material_on<E: EntityEvent>(
    new_material: Handle<StandardMaterial>,
) -> impl Fn(On<E>, Query<&mut MeshMaterial3d<StandardMaterial>>) {
    // An observer closure that captures `new_material`. We do this to avoid needing to write four
    // versions of this observer, each triggered by a different event and with a different hardcoded
    // material. Instead, the event type is a generic, and the material is passed in.
    move |event, mut query| {
        if let Ok(mut material) = query.get_mut(event.event_target()) {
            material.0 = new_material.clone();
        }
    }
}

fn start_flight_earth(
    _press: On<PointerPress>,
    timer: ResMut<Clock>,
    simulation: ResMut<Simulation>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    setup_flight(
        TickMode::Earth,
        simulation,
        timer,
        &mut commands,
        &mut meshes,
        &mut materials,
    );
}

fn start_flight_spaceship(
    _press: On<PointerPress>,
    timer: ResMut<Clock>,
    simulation: ResMut<Simulation>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    setup_flight(
        TickMode::Spaceship,
        simulation,
        timer,
        &mut commands,
        &mut meshes,
        &mut materials,
    );
}

/*fn start_man_reaction(
    press: On<PointerPress>,
    mut men: Query<&mut AnimationShape>,
    trafos: Query<(&mut Transform, &AnimationShape)>,
) {
    let man = men.get_mut(press.entity).unwrap();
    for (mut trafo_man, a) in trafos {
        if man.object == a.object {
            trafo_man.rotate_y(PI/2.);
        }    
    }
}*/

fn setup_flight(
    mode: TickMode,
    mut simulation: ResMut<Simulation>,
    mut timer: ResMut<Clock>,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // remove all traces from last flight
    commands.despawn_all_where::<&FlightObject, ()>(|_| true);

    // mark button for selected tick mode
    let color = match mode {
        TickMode::Earth => color_earth(),
        _ => color_spaceship(),
    };
    let material_handle_button = material(color, materials);

    commands.spawn((
        Mesh3d(meshes.add(Extrusion::new(Annulus::new(0.46, 0.5), 0.1))),
        MeshMaterial3d(material_handle_button),
        Transform::from_xyz(
            match mode {
                TickMode::Earth => X_ANIMATION_EARTH,
                _ => X_ANIMATION_SPACESHIP,
            } - 0.25,
            Y_BUTTONS,
            Z_ANIMATION,
        ),
        FlightObject,
    ));

    timer.0.reset();

    simulation.flight = Flight::new_star_flight(mode);
    simulation.tick_number = 0;

    //Earth
    let material_handle_earth = material(color_earth(), materials);
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(RADIUS_EARTH))),
        MeshMaterial3d(material_handle_earth),
        Transform::from_translation(point(
            SpaceTime { x: 0.0, t: 0.0 },
            Z_DIAGRAM - RADIUS_EARTH,
        )),
        Earth,
        FlightObject,
    ));

    //Star (Target)
    let material_handle_earth = material(color_star(), materials);
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(RADIUS_STAR))),
        MeshMaterial3d(material_handle_earth),
        Transform::from_translation(point(SpaceTime { x: 0.0, t: 0.0 }, Z_DIAGRAM - RADIUS_STAR)),
        Star,
        FlightObject,
    ));

    //Ship
    let material_handle_ship = material(color_spaceship(), materials);

    let material_handle_flame = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.6, 0., 0.6),
        reflectance: 0.02,
        alpha_mode: AlphaMode::AlphaToCoverage,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });
    commands
        .spawn((
            Mesh3d(meshes.add(Cone::new(0.1, 0.2))),
            MeshMaterial3d(material_handle_ship.clone()),
            Transform::from_translation(point2(SpaceTime { x: 0.0, t: 0.0 }))
                .with_rotation(Quat::from_rotation_z(-PI / 2.)),
            Spaceship { last_phase: 0 },
            FlightObject,
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.1, 0.2))),
                MeshMaterial3d(material_handle_ship.clone()),
                Transform::from_xyz(0., -0.2, 0.),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(0.08, 0.2))),
                MeshMaterial3d(material_handle_flame),
                Transform::from_xyz(0., -0.41, 0.),
                Flame,
            ));
            parent.spawn((
                PointLight {
                    shadow_maps_enabled: true,
                    intensity: 10_000.,
                    range: 100.0,
                    shadow_depth_bias: 0.2,
                    ..default()
                },
                Transform::from_xyz(0., -0.6, 0.),
                Flame,
            ));
        });
    setup_animation(AnimationObject::Earthman, commands, meshes, materials);
    setup_animation(AnimationObject::Spaceman, commands, meshes, materials);
}

fn material(
    color: Color,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        reflectance: 0.02,
        alpha_mode: AlphaMode::Opaque,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    })
}

fn color_earth() -> Color {
    Color::srgb(0.3, 0.3, 1.)
}

fn color_spaceship() -> Color {
    Color::Srgba(SILVER)
}

fn color_star() -> Color {
    Color::srgb(1., 0.3, 0.3)
}

fn color_time() -> Color {
    Color::srgb(0.3, 1.0, 0.3)
}

fn setup_animation(
    animation_object: AnimationObject,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let (color, x, create_spaceship) = match animation_object {
        AnimationObject::Earthman => (color_earth(), X_ANIMATION_EARTH, false),
        AnimationObject::Spaceman => (color_spaceship(), X_ANIMATION_SPACESHIP, false),//true),
    };

    let material_handle_mode = material(color, materials);

    let material_handle_hair = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.9, 0.9),
        reflectance: 0.02,
        alpha_mode: AlphaMode::Opaque,
        metallic: 0.0,
        perceptual_roughness: 0.8,
        unlit: false,
        ..default()
    });

    let material_handle_nose = materials.add(StandardMaterial {
        base_color: Color::srgb(0.99, 0.3, 0.1),
        reflectance: 0.02,
        alpha_mode: AlphaMode::Opaque,
        metallic: 0.0,
        perceptual_roughness: 0.8,
        unlit: false,
        ..default()
    });

    let material_handle_head = materials.add(StandardMaterial {
        base_color: Color::srgb(0.99, 0.7, 0.2),
        reflectance: 0.02,
        alpha_mode: AlphaMode::Opaque,
        metallic: 0.0,
        perceptual_roughness: 0.8,
        unlit: false,
        ..default()
    });

    let material_handle_eye = material(Color::srgb(0.1, 0.1, 0.1), materials);

    let material_handle_red = material(color_star(), materials);

    let material_handle_ship = materials.add(StandardMaterial {
        base_color: Color::srgba(0.7, 0.7, 0.7, 0.1),
        reflectance: 0.02,
        alpha_mode: AlphaMode::Blend,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });

    let position = Vec3 {
        x,
        y: Y_ANIMATION,
        z: Z_ANIMATION,
    };

    commands
        .spawn((
            // Head
            Mesh3d(meshes.add(Sphere::new(0.45))),
            MeshMaterial3d(material_handle_head.clone()),
            Transform::from_translation(position),
            FlightObject,
            AnimationShape {
                object: animation_object,
                part: AnimationPart::Head,
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                // CapBottom
                Mesh3d(meshes.add(Torus::new(0.1, 0.35))),
                MeshMaterial3d(material_handle_red.clone()),
                FlightObject,
                Transform::from_xyz(0., 0.45, 0.),
                AnimationShape {
                    object: animation_object,
                    part: AnimationPart::CapBottom,
                },
            ));
            parent.spawn((
                // Hair
                Mesh3d(meshes.add(Torus::new(0.15, 0.4))),
                MeshMaterial3d(material_handle_hair.clone()),
                FlightObject,
                Transform::from_xyz(0., 0.3, 0.),
                AnimationShape {
                    object: animation_object,
                    part: AnimationPart::Hair,
                },
            ));
            parent.spawn((
                // Collar
                Mesh3d(meshes.add(Torus::new(0.15, 0.39))),
                MeshMaterial3d(material_handle_red.clone()),
                FlightObject,
                Transform::from_xyz(0., -0.5, 0.),
            ));
            parent.spawn((
                // Nose
                Mesh3d(meshes.add(Sphere::new(0.15))),
                MeshMaterial3d(material_handle_nose.clone()),
                FlightObject,
                Transform::from_xyz(0., -0.1, 0.43),
            ));
            parent.spawn((
                // Smile
                Mesh3d(meshes.add(Cone::new(0.21,0.1))),
                MeshMaterial3d(material_handle_red.clone()),
                FlightObject,
                Transform::from_xyz(0., -0.14, 0.37).with_rotation(Quat::from_rotation_x(PI/2.)),
            ));

            parent.spawn((
                // Eyebrow left
                Mesh3d(meshes.add(Capsule3d::new(0.07, 0.14))),
                MeshMaterial3d(material_handle_hair.clone()),
                FlightObject,
                Transform::from_xyz(-0.2, 0.1, 0.43).with_rotation(Quat::from_rotation_z(PI / 2.)),
            ));
            parent.spawn((
                // Eyebrow right
                Mesh3d(meshes.add(Capsule3d::new(0.07, 0.14))),
                MeshMaterial3d(material_handle_hair.clone()),
                FlightObject,
                Transform::from_xyz(0.2, 0.1, 0.43).with_rotation(Quat::from_rotation_z(PI / 2.)),
            ));

            parent.spawn((
                // Eye left
                Mesh3d(meshes.add(Sphere::new(0.07))),
                MeshMaterial3d(material_handle_eye.clone()),
                FlightObject,
                Transform::from_xyz(-0.2, 0., 0.43),
            ));
            parent.spawn((
                // Eye right
                Mesh3d(meshes.add(Sphere::new(0.07))),
                MeshMaterial3d(material_handle_eye.clone()),
                FlightObject,
                Transform::from_xyz(0.2, 0., 0.43),
            ));

            parent.spawn((
                // Body
                Mesh3d(meshes.add(ConicalFrustum::default())),
                MeshMaterial3d(material_handle_red.clone()),
                FlightObject,
                Transform::from_xyz(0., -0.58, 0.),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.32, 1.0))),
                MeshMaterial3d(material_handle_hair.clone()),
                FlightObject,
                AnimationShape {
                    object: animation_object,
                    part: AnimationPart::Beard,
                },
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(0.3, 1.0))),
                MeshMaterial3d(material_handle_red.clone()),
                FlightObject,
                AnimationShape {
                    object: animation_object,
                    part: AnimationPart::Cap,
                },
            ));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.3))),
                MeshMaterial3d(material_handle_mode.clone()),
                FlightObject,
                AnimationShape {
                    object: animation_object,
                    part: AnimationPart::Pompom,
                },
            ));
            if create_spaceship {
                parent.spawn((
                    Mesh3d(meshes.add(Cylinder::new(2., 1.3))),
                    MeshMaterial3d(material_handle_ship.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(PI / 2.)),
                    FlightObject,
                ));
                parent.spawn((
                    Mesh3d(meshes.add(Cone::new(2., 1.3))),
                    MeshMaterial3d(material_handle_ship.clone()),
                    Transform::from_xyz(1.3, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_z(-PI / 2.)),
                    FlightObject,
                ));
                parent.spawn((
                    PointLight {
                        shadow_maps_enabled: true,
                        intensity: 100_000.,
                        range: 10.0,
                        shadow_depth_bias: 0.2,
                        ..default()
                    },
                    Transform::from_xyz(0.1, 0.1, 1.3),
                ));
            }
        })/*.observe(start_man_reaction)*/;
}

////////////////////////////////////////////
// Relativity Flight

fn update_diagram_time_dilatation(
    my_time: f32,
    other_time: f32,
    my_color: Color,
    other_color: Color,
    offset_y: f32,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let offset_x = X_DIAGRAM;
    let scale = SCALE_DIAGRAM;
    let z = Z_DIAGRAM;

    // time delta
    let x = my_time * scale + offset_x;
    let y = (other_time - my_time) * scale;

    let point1 = Vec3::new(x, offset_y, z);
    let point2 = Vec3::new(x, y + offset_y, z);

    let other_material_handle = materials.add(StandardMaterial {
        base_color: other_color,
        reflectance: 0.02,
        alpha_mode: AlphaMode::Blend,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });

    let my_material_handle = materials.add(StandardMaterial {
        base_color: my_color,
        reflectance: 0.02,
        alpha_mode: AlphaMode::Blend,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });

    commands.spawn((
        Mesh3d(meshes.add(Segment3d::new(point1, point2))),
        MeshMaterial3d(other_material_handle.clone()),
        FlightObject,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.03))),
        MeshMaterial3d(my_material_handle.clone()),
        Transform::from_translation(point1),
        FlightObject,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.03))),
        MeshMaterial3d(other_material_handle.clone()),
        Transform::from_translation(point2),
        FlightObject,
    ));

    //time stretch
    /*
    let point1 = Vec3::new(my_time * scale + offset_x, 0.01 + offset_y, z);
    let point2 = Vec3::new(other_time * scale + offset_x, 1.5 + offset_y, z);

    commands.spawn((
        Mesh3d(meshes.add(Segment3d::new(point1, point2))),
        MeshMaterial3d(other_material_handle.clone()),
        FlightObject,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.03))),
        MeshMaterial3d(other_material_handle.clone()),
        Transform::from_translation(point2),
        FlightObject,
    ));
    */
}

fn point(space_time_rest: SpaceTime, z: f32) -> Vec3 {
    Vec3 {
        x: space_time_rest.x * SCALE_DIAGRAM + X_FLIGHT_DIAGRAM,
        y: space_time_rest.t * SCALE_DIAGRAM + Y_FLIGHT_DIAGRAM,
        z,
    }
}

fn point2(space_time_rest: SpaceTime) -> Vec3 {
    point(space_time_rest, Z_DIAGRAM)
}

fn direction(space_time_rest: SpaceTime) -> Vec3 {
    Vec3 {
        x: space_time_rest.x * SCALE_DIAGRAM,
        y: space_time_rest.t * SCALE_DIAGRAM,
        z: 0.,
    }
}

fn draw_system(
    space_time: SpaceTime,
    v: f32,
    _tau: f32,
    color: Color,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let c = Flight::c();

    let t1 = SpaceTime { x: 0., t: 10. };
    let x1 = SpaceTime { x: 10., t: 0. };
    let t_axis = direction(inverse_lorentz_transform(t1, v, c));
    let x_axis = direction(inverse_lorentz_transform(x1, v, c));

    let origin = point2(space_time);

    let material_handle = materials.add(StandardMaterial {
        base_color: color,
        reflectance: 0.02,
        alpha_mode: AlphaMode::Blend,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });

    // Axes
    commands.spawn((
        Mesh3d(meshes.add(Segment3d::new(origin, origin + x_axis))),
        MeshMaterial3d(material_handle.clone()),
        FlightObject,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Segment3d::new(origin, origin + t_axis))),
        MeshMaterial3d(material_handle.clone()),
        FlightObject,
    ));
}

fn update_earth(simulation: ResMut<Simulation>, earth: Query<&mut Transform, With<Earth>>) {
    for mut e in earth {
        e.translation = point(
            simulation.flight.space_time_earth(),
            Z_DIAGRAM - RADIUS_EARTH,
        );
        if simulation.flight.tick_mode() == TickMode::Spaceship {
            let factor_earth = simulation.flight.length_contraction_factor();
            e.scale = Vec3 {
                x: factor_earth,
                y: 1.,
                z: 1.,
            };
        }
    }
}

fn update_star(simulation: ResMut<Simulation>, star: Query<&mut Transform, With<Star>>) {
    for mut s in star {
        s.translation = point(simulation.flight.space_time_star(), Z_DIAGRAM - RADIUS_STAR);
        if simulation.flight.tick_mode() == TickMode::Spaceship {
            let factor_star = simulation.flight.length_contraction_factor();
            s.scale = Vec3 {
                x: factor_star,
                y: 1.,
                z: 1.,
            };
        }
    }
}

fn update_spaceship(
    mut commands: Commands,
    simulation: ResMut<Simulation>,
    spaceship: Query<(Entity, &mut Transform, &mut Spaceship)>,
) {
    for (entity, mut t, mut s) in spaceship {
        // if a new phase with rotation has just started
        if simulation.flight.current_phase() != s.last_phase && simulation.flight.rotate_spaceship()
        {
            commands.entity(entity).insert(SpinAnimation {
                start_rotation: t.rotation,
                timer: Timer::from_seconds(1., TimerMode::Once),
                target_angle: PI,
            });
        }
        s.last_phase = simulation.flight.current_phase();

        t.translation = point2(simulation.flight.space_time_ship());

        if simulation.flight.tick_mode() == TickMode::Earth {
            let factor_spaceship = simulation.flight.length_contraction_factor();
            t.scale = Vec3 {
                x: 1.,
                y: factor_spaceship, // ship is rotated, so it is not x but y
                z: 1.,
            };
        }
    }
}

fn update_spin_animation(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut SpinAnimation)>,
) {
    for (entity, mut transform, mut anim) in &mut query {
        anim.timer.tick(time.delta());

        // Fortschritt zwischen 0.0 und 1.0 (optional mit Easing-Kurve kombinierbar)
        let part = anim.timer.fraction();

        // Zusätzliche Drehung um die globale Y-Achse berechnen
        let added_y = Quat::from_rotation_y(anim.target_angle * part);

        // WICHTIG: Reihenfolge bei Quaternionen!
        // added_y * start_rotation -> dreht um die GLOBALE Y-Achse
        // start_rotation * added_y -> dreht um die LOKALE Y-Achse
        transform.rotation = added_y * anim.start_rotation;

        // Komponente entfernen, wenn die Animation fertig ist
        if anim.timer.is_finished() {
            commands.entity(entity).remove::<SpinAnimation>();
        }
    }
}

fn update_flame(query: Query<&mut Visibility, With<Flame>>, simulation: Res<Simulation>) {
    for mut v in query {
        *v = if simulation.flight.is_glide() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        }
    }
}

fn draw_3d_gizmo_text(text: &str, position: Vec3, color: Color, gizmos: &mut Gizmos) {
    draw_3d_gizmo_text_rotated(text, position, color, Quat::IDENTITY, gizmos);
}

fn draw_3d_gizmo_vertical_text(text: &str, position: Vec3, color: Color, gizmos: &mut Gizmos) {
    draw_3d_gizmo_text_rotated(
        text,
        position,
        color,
        Quat::from_rotation_z(PI / 2.),
        gizmos,
    );
}

fn draw_3d_gizmo_text_rotated(
    text: &str,
    position: Vec3,
    color: Color,
    rotation: Quat,
    gizmos: &mut Gizmos,
) {
    gizmos.text(
        Isometry3d::new(position, rotation),
        text,
        0.15,
        Vec2::ZERO,
        color,
    );
}

fn update_standard_gizmos(gizmos: &mut Gizmos) {
    draw_3d_gizmo_text(
        "Earth's\nPerspective",
        Vec3::new(X_ANIMATION_EARTH, Y_BUTTONS + 0.8, Z_ANIMATION),
        color_spaceship(),
        gizmos,
    );

    draw_3d_gizmo_text(
        "Spaceship's\nPerspective",
        Vec3::new(X_ANIMATION_SPACESHIP, Y_BUTTONS + 0.8, Z_ANIMATION),
        color_spaceship(),
        gizmos,
    );
}

fn update_init_gizmos(gizmos: &mut Gizmos) {
    let x = X_ANIMATION_EARTH + (X_ANIMATION_SPACESHIP - X_ANIMATION_EARTH) * 0.5 + 0.5;
    draw_3d_gizmo_text(
"> Relativistic Flight to Proxima Centauri <

Start Spaceship's Perspective
and see how the space and time axes 
of the little spaceship change
depending on the relative 
velocity to Earth.

Lines of Simultaneity depend on
the perspective. This is the key
to understanding the twin paradox.

Enjoy!",
        Vec3::new(x, Y_BUTTONS - 4., Z_ANIMATION),
        color_spaceship(),
        gizmos,
    );
}

fn update_gizmos(simulation: Res<Simulation>, mut gizmos: Gizmos) {
    update_standard_gizmos(&mut gizmos);

    if simulation.flight.tau_earth() == 0. {
        // simulation has not yet started
        update_init_gizmos(&mut gizmos);
        return;
    }

    // gizmos at simulation time

    let color_space = Color::WHITE;
    let color_time = color_time();

    // Headline
    let x = X_ANIMATION_EARTH + (X_ANIMATION_SPACESHIP - X_ANIMATION_EARTH) * 0.5;
    draw_3d_gizmo_text(
        "Flight to Proxima Centauri",
        Vec3::new(x, Y_BUTTONS + 1.5, Z_ANIMATION),
        color_spaceship(),
        &mut gizmos,
    );

    // Minkowski axes
    draw_3d_gizmo_text(
        "Space",
        point2(SpaceTime { x: 45., t: 2.3 }),
        Color::srgb(1.0, 1.0, 1.0),
        &mut gizmos,
    );

    gizmos.arrow(
        point2(SpaceTime { x: 40., t: 4. }),
        point2(SpaceTime { x: 50., t: 4. }),
        Color::srgb(1.0, 1.0, 1.0),
    );

    draw_3d_gizmo_vertical_text(
        "Time",
        point2(SpaceTime { x: 46.7, t: 10. }),
        color_time,
        &mut gizmos,
    );

    gizmos.arrow(
        point2(SpaceTime { x: 45., t: 5. }),
        point2(SpaceTime { x: 45., t: 15. }),
       color_time,
    );

    // position of spaceship in space and time
    let space_time_ship = simulation.flight.space_time_ship();
    let point_ship = point2(space_time_ship);
    // earth
    let space_time_earth = simulation.flight.space_time_earth();
    let point_earth = point2(space_time_earth);
    // star
    let space_time_star = simulation.flight.space_time_star();
    let point_star = point2(space_time_star);

    // simultaneity plane
    gizmos.line(point_ship,point_earth,Color::WHITE);

    let insert_at = point_earth.midpoint(point_star) + Vec3::new(0.0,OFFSET_TEXT,-OFFSET_TEXT);
    let dir = (point_star - point_earth).normalize();
    draw_3d_gizmo_text_rotated("Simultaneity", 
        insert_at,
        color_spaceship(),
        Quat::from_rotation_arc(Vec3::new(1.,0.,0.), dir), 
        &mut gizmos);

    // coordinate system symbol 
    // of current tick_mode system
    let (space_time_cur_mode, v, my_system, other_system) = match simulation.flight.tick_mode() {
        TickMode::Earth => (
            space_time_earth,
            simulation.flight.v_earth(),
            "Earth",
            "Spaceship",
        ),
        TickMode::Spaceship => (
            space_time_ship,
            simulation.flight.v(),
            "Spaceship",
            "Earth",
        ),
        TickMode::Rest => (
            simulation.flight.space_time_rest(),
            0.0,
            "Rest",
            "Spaceship",
        ),
    };

    let c = Flight::c();
    let t1 = SpaceTime { x: 0., t: 10. };
    let x1 = SpaceTime { x: 10., t: 0. };
    let t_axis = direction(inverse_lorentz_transform(t1, v, c));
    let x_axis = direction(inverse_lorentz_transform(x1, v, c));

    let origin = point2(space_time_cur_mode);

    gizmos.arrow(origin, origin + x_axis, color_space);
    gizmos.arrow(origin, origin + t_axis, color_time);

    // time dilatation diagrams
    let p = Vec3::new(X_DIAGRAM + 1.3, Y_DIAGRAM_TO_STAR - OFFSET_TEXT, Z_DIAGRAM);
    let text = &format!("{} Time ->", my_system);
    draw_3d_gizmo_text(text, p, color_time, &mut gizmos);

    let p = Vec3::new(X_DIAGRAM - OFFSET_TEXT, Y_DIAGRAM_TO_STAR + 1., Z_DIAGRAM);
    let text = &format!(" Star - {} Time", my_system);
    draw_3d_gizmo_vertical_text(text, p, color_time, &mut gizmos);

    let p = Vec3::new(
        X_DIAGRAM + 1.3,
        Y_DIAGRAM_TO_MODE_SYSTEM + OFFSET_TEXT,
        Z_DIAGRAM,
    );
    let text = &format!("{} Time ->", my_system);
    draw_3d_gizmo_text(text, p, color_time, &mut gizmos);

    let p = Vec3::new(X_DIAGRAM - OFFSET_TEXT, Y_DIAGRAM_TO_MODE_SYSTEM, Z_DIAGRAM);
    let text = &format!("{} - {} Time", other_system, my_system);
    draw_3d_gizmo_vertical_text(text, p, color_time, &mut gizmos);
}

fn update_simulation(
    time: Res<Time>,
    mut timer: ResMut<Clock>,
    mut commands: Commands,
    mut simulation: ResMut<Simulation>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !timer.0.tick(time.delta()).is_finished() {
        return;
    }

    let delta_time = 0.06;
    simulation.tick_number += 1;
    let show_details = simulation.tick_number.is_multiple_of(20);
    if !simulation.flight.tick(delta_time) {
        return;
    };

    // position in space and time [rest system]
    let space_time_ship = simulation.flight.space_time_ship();
    let space_time_earth = simulation.flight.space_time_earth();
    let space_time_star = simulation.flight.space_time_star();

    let phase = simulation.flight.current_phase();

    // local time depending as measured from tick_mode system
    let tau_spaceship = simulation.flight.tau_spaceship();
    let tau_earth = simulation.flight.tau_earth();
    let tau_star = simulation.flight.tau_star();

    // color & material
    let color_spaceship = match phase {
        0 => Color::srgb_u8(0, 255, 0),
        1 => Color::srgb_u8(0, 0, 255),
        2 => Color::srgb_u8(255, 0, 255),
        3 => Color::srgb_u8(0, 0, 255),
        4 => Color::srgb_u8(0, 255, 255),
        5 => Color::srgb_u8(0, 0, 255),
        6 => Color::Srgba(GOLD),
        7 => Color::Srgba(HOT_PINK),
        8 => Color::srgb_u8(255, 255, 0),
        9 => Color::srgb_u8(0, 255, 255),
        10 => Color::srgb_u8(255, 0, 0),
        11 => Color::srgb_u8(255, 0, 255),
        _ => Color::srgb_u8(255, 255, 255),
    };
    let material_handle_spaceship = materials.add(StandardMaterial {
        base_color: color_spaceship,
        reflectance: 0.02,
        alpha_mode: AlphaMode::Blend,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });

    if !show_details {
        return;
    }

    // simultaneity plane
    commands.spawn((
        Mesh3d(meshes.add(Segment3d::new(
            point2(space_time_star),
            point2(space_time_earth),
        ))),
        MeshMaterial3d(material_handle_spaceship.clone()),
        FlightObject,
    ));

    let color_earth = Color::srgb(0.3, 0.3, 1.0);
    let color_star = Color::srgb(1.0, 0.3, 0.3);
    let size_trace = 0.03;

    // Spaceship
    if simulation.flight.tick_mode() == TickMode::Spaceship {
        // diagram observation from Spaceship
        update_diagram_time_dilatation(
            tau_spaceship,
            tau_earth,
            color_spaceship,
            color_earth,
            Y_DIAGRAM_TO_MODE_SYSTEM,
            &mut commands,
            &mut meshes,
            &mut materials,
        );
    }
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(size_trace))),
        MeshMaterial3d(material_handle_spaceship.clone()),
        Transform::from_translation(point2(space_time_ship)),
        FlightObject,
    ));

    // Earth
    if simulation.flight.tick_mode() == TickMode::Earth {
        // diagram observation from Earth
        let tau_earth = simulation.flight.tau_earth();
        update_diagram_time_dilatation(
            tau_earth,
            tau_spaceship,
            color_earth,
            color_spaceship,
            Y_DIAGRAM_TO_MODE_SYSTEM,
            &mut commands,
            &mut meshes,
            &mut materials,
        );
    }
    let material_handle_earth = materials.add(StandardMaterial {
        base_color: color_earth,
        reflectance: 0.02,
        alpha_mode: AlphaMode::Blend,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(size_trace))),
        MeshMaterial3d(material_handle_earth.clone()),
        Transform::from_translation(point2(space_time_earth)),
        FlightObject,
    ));

    // Star
    let material_handle_rest = materials.add(StandardMaterial {
        base_color: color_star,
        reflectance: 0.01,
        alpha_mode: AlphaMode::Blend,
        metallic: 0.9,
        perceptual_roughness: 0.1,
        unlit: false,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(size_trace))),
        MeshMaterial3d(material_handle_rest.clone()),
        Transform::from_translation(point2(space_time_star)),
        FlightObject,
    ));

    if simulation.flight.tick_mode() == TickMode::Spaceship {
        // diagram observation star from Spaceship
        update_diagram_time_dilatation(
            tau_spaceship,
            tau_star,
            color_spaceship,
            color_star,
            Y_DIAGRAM_TO_STAR,
            &mut commands,
            &mut meshes,
            &mut materials,
        );
    }
    if simulation.flight.tick_mode() == TickMode::Earth {
        // diagram observation star from Earth
        update_diagram_time_dilatation(
            tau_earth,
            tau_star,
            color_earth,
            color_star,
            Y_DIAGRAM_TO_STAR,
            &mut commands,
            &mut meshes,
            &mut materials,
        );
    }

    // Rest
    let space_time_rest = SpaceTime {
        x: 0.0,
        t: space_time_ship.t,
    };
    if simulation.flight.tick_mode() == TickMode::Rest {
        draw_system(
            space_time_rest,
            0.0,
            simulation.flight.tau_earth(),
            color_spaceship,
            &mut commands,
            &mut meshes,
            &mut materials,
        );

        let material_handle_rest = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 1.0, 1.0),
            reflectance: 0.01,
            alpha_mode: AlphaMode::Blend,
            metallic: 0.9,
            perceptual_roughness: 0.1,
            unlit: false,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(size_trace))),
            MeshMaterial3d(material_handle_rest.clone()),
            Transform::from_translation(point2(space_time_rest)),
            FlightObject,
        ));
    }
}

fn update_animation(
    simulation: ResMut<Simulation>,
    query: Query<(&mut Transform, &AnimationShape)>,
) {
    let tau_earth = simulation.flight.tau_earth();
    let tau_spaceship = simulation.flight.tau_spaceship();
    let (contraction_earthman, contraction_spaceman) = match simulation.flight.tick_mode() {
        TickMode::Spaceship => (simulation.flight.length_contraction_factor(), 1.),
        _ => (1., simulation.flight.length_contraction_factor()),
    };

    for (mut t, a) in query {
        match a.object {
            AnimationObject::Earthman => {
                update_animation_parts(tau_earth, contraction_earthman, &mut t, a)
            }
            AnimationObject::Spaceman => {
                update_animation_parts(tau_spaceship, contraction_spaceman, &mut t, a)
            }
        }
    }
}

fn update_animation_parts(tau: f32, contraction: f32, trafo: &mut Transform, a: &AnimationShape) {
    match a.part {
        AnimationPart::Head => {
            trafo.scale = Vec3::new(contraction, 1., 1.);
            let rotation = Quat::from_rotation_y(-tau.sin() * 0.02 * PI / 2.);
            trafo.rotation = rotation;
        }
        AnimationPart::Beard => {
            let length = tau / 70.;
            trafo.rotation = Quat::from_rotation_x(-PI / 4.);
            trafo.translation = Vec3::new(0., -0.1 - length / 2., length / 2.);
            trafo.scale = Vec3::new(1., length, 1.);
        }
        AnimationPart::Pompom => {
            let position = Vec3::new(0.8 * tau.sin(), 0.4 + tau.cos().abs(), 0.0);
            trafo.translation = position;
        }
        AnimationPart::Cap => {
            let translation = Vec3::new(0., 0.8, 0.);
            *trafo = Transform::from_translation(translation);
            let rotation = Quat::from_rotation_z(-tau.sin() * 0.8 * PI / 2.);
            trafo.rotate_around(Vec3::new(0., 0.35, 0.), rotation);
        }
        AnimationPart::CapBottom => {
            let translation = Vec3::new(0., 0.45, 0.);
            *trafo = Transform::from_translation(translation);
            let rotation = Quat::from_rotation_z(-tau.sin() * 0.22 * PI / 2.);
            trafo.rotate_around(Vec3::new(0., 0.35, 0.), rotation);
        }
        AnimationPart::Hair => {
            let translation = Vec3::new(0., 0.3, 0.);
            *trafo = Transform::from_translation(translation);
            let rotation = Quat::from_rotation_z(-tau.sin() * 0.1 * PI / 2.);
            trafo.rotate_around(Vec3::new(0., 0.35, 0.), rotation);
        }
    }
}
