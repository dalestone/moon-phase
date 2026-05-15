use std::f32::consts::{PI, TAU};

use bevy::core_pipeline::bloom::Bloom;
use bevy::math::primitives::Sphere;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const SUN_RADIUS: f32 = 3.0;
const EARTH_RADIUS: f32 = 1.0;
const MOON_RADIUS: f32 = 0.27;
const CLOUD_RADIUS: f32 = 1.03;
const ATMOSPHERE_RADIUS: f32 = 1.09;
const SUN_HALO_RADIUS: f32 = 3.75;
const EARTH_ORBIT_RADIUS: f32 = 24.0;
const MOON_ORBIT_RADIUS: f32 = 4.0;
const CAMERA_EARTH_SURFACE_HEIGHT: f32 = 0.18;
const LUNAR_ORBIT_DAYS: f32 = 29.53;
const EARTH_ORBIT_DAYS: f32 = 365.25;
const STARFIELD_RADIUS: f32 = 140.0;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.01, 0.01, 0.03)))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.08, 0.09, 0.16),
            brightness: 18.0,
        })
        .insert_resource(SimulationState {
            elapsed_days: 0.0,
            days_per_second: 6.0,
            paused: false,
            camera_mode: CameraMode::EarthView,
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Moon Cycle Simulator".into(),
                resolution: (1440.0, 900.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                handle_input,
                advance_simulation,
                update_orbits,
                update_camera,
                update_hud,
                draw_orbit_gizmos,
            ),
        )
        .run();
}

#[derive(Resource)]
struct SimulationState {
    elapsed_days: f32,
    days_per_second: f32,
    paused: bool,
    camera_mode: CameraMode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CameraMode {
    EarthView,
    OrbitView,
}

#[derive(Component)]
struct Earth;

#[derive(Component)]
struct Moon;

#[derive(Component)]
struct MoonPivot;

#[derive(Component)]
struct MainCamera;

#[derive(Component)]
struct CloudLayer;

#[derive(Component)]
struct AtmosphereLayer;

#[derive(Component)]
struct SunHalo;

#[derive(Component)]
struct HudText;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let earth_texture = images.add(generate_earth_texture(1024));
    let cloud_texture = images.add(generate_cloud_texture(1024));
    let moon_texture = images.add(generate_moon_texture(512));
    let sun_texture = images.add(generate_sun_texture(512));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(EARTH_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(earth_texture),
            perceptual_roughness: 0.98,
            metallic: 0.0,
            ..default()
        })),
        Transform::from_xyz(EARTH_ORBIT_RADIUS, 0.0, 0.0),
        Earth,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(CLOUD_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.65),
            base_color_texture: Some(cloud_texture),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.8,
            unlit: false,
            cull_mode: None,
            ..default()
        })),
        Transform::from_xyz(EARTH_ORBIT_RADIUS, 0.0, 0.0),
        CloudLayer,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(ATMOSPHERE_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.24, 0.58, 1.0, 0.12),
            emissive: LinearRgba::rgb(0.05, 0.14, 0.3),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        Transform::from_xyz(EARTH_ORBIT_RADIUS, 0.0, 0.0),
        AtmosphereLayer,
    ));

    let moon_pivot = commands
        .spawn((
            Transform::from_translation(Vec3::new(EARTH_ORBIT_RADIUS, 0.0, 0.0)),
            GlobalTransform::default(),
            MoonPivot,
        ))
        .id();

    let moon = commands
        .spawn((
            Mesh3d(meshes.add(Sphere::new(MOON_RADIUS))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(moon_texture),
                perceptual_roughness: 1.0,
                metallic: 0.0,
                ..default()
            })),
            Transform::from_xyz(MOON_ORBIT_RADIUS, 0.2, 0.0),
            Moon,
        ))
        .id();

    commands.entity(moon_pivot).add_child(moon);

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(SUN_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(18.0, 12.0, 6.5),
            base_color_texture: Some(sun_texture),
            base_color: Color::srgb(1.0, 0.92, 0.72),
            unlit: true,
            ..default()
        })),
        Transform::default(),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(SUN_HALO_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.64, 0.18, 0.08),
            emissive: LinearRgba::rgb(7.5, 3.8, 1.2),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        Transform::default(),
        SunHalo,
    ));

    commands.spawn((
        PointLight {
            intensity: 9_000_000.0,
            range: 200.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::default(),
    ));

    commands.spawn((
        Camera3d::default(),
        Camera {
            hdr: true,
            ..default()
        },
        Bloom::NATURAL,
        Transform::from_xyz(EARTH_ORBIT_RADIUS + 0.0, 0.8, MOON_ORBIT_RADIUS + 0.8)
            .looking_at(Vec3::new(EARTH_ORBIT_RADIUS, 0.2, 0.0), Vec3::Y),
        MainCamera,
    ));

    commands.spawn((
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            left: Val::Px(16.0),
            ..default()
        },
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.96, 1.0)),
        HudText,
    ));

    spawn_starfield(&mut commands, &mut meshes, &mut materials);
}

fn handle_input(keys: Res<ButtonInput<KeyCode>>, mut sim: ResMut<SimulationState>) {
    if keys.just_pressed(KeyCode::Space) {
        sim.paused = !sim.paused;
    }

    if keys.just_pressed(KeyCode::KeyV) {
        sim.camera_mode = match sim.camera_mode {
            CameraMode::EarthView => CameraMode::OrbitView,
            CameraMode::OrbitView => CameraMode::EarthView,
        };
    }

    if keys.just_pressed(KeyCode::KeyR) {
        sim.elapsed_days = 0.0;
    }

    if keys.just_pressed(KeyCode::ArrowUp) {
        sim.days_per_second = (sim.days_per_second + 1.0).min(30.0);
    }

    if keys.just_pressed(KeyCode::ArrowDown) {
        sim.days_per_second = (sim.days_per_second - 1.0).max(0.5);
    }
}

fn advance_simulation(time: Res<Time>, mut sim: ResMut<SimulationState>) {
    if !sim.paused {
        sim.elapsed_days += time.delta_secs() * sim.days_per_second;
    }
}

fn update_orbits(
    sim: Res<SimulationState>,
    mut transforms: ParamSet<(
        Query<&mut Transform, With<Earth>>,
        Query<&mut Transform, With<CloudLayer>>,
        Query<&mut Transform, With<AtmosphereLayer>>,
        Query<&mut Transform, With<MoonPivot>>,
        Query<&mut Transform, With<Moon>>,
        Query<&mut Transform, With<SunHalo>>,
    )>,
) {
    let earth_angle = sim.elapsed_days / EARTH_ORBIT_DAYS * TAU;
    let moon_angle = sim.elapsed_days / LUNAR_ORBIT_DAYS * TAU;

    let earth_pos = Vec3::new(
        EARTH_ORBIT_RADIUS * earth_angle.cos(),
        0.0,
        EARTH_ORBIT_RADIUS * earth_angle.sin(),
    );

    let moon_offset = Vec3::new(
        MOON_ORBIT_RADIUS * moon_angle.cos(),
        0.35 * moon_angle.sin(),
        MOON_ORBIT_RADIUS * moon_angle.sin(),
    );

    {
        let mut earth_query = transforms.p0();
        let mut earth = earth_query.single_mut();
        earth.translation = earth_pos;
        earth.rotation = Quat::from_rotation_y(sim.elapsed_days * TAU * 0.12);
    }

    {
        let mut cloud_query = transforms.p1();
        let mut clouds = cloud_query.single_mut();
        clouds.translation = earth_pos;
        clouds.rotation = Quat::from_rotation_y(sim.elapsed_days * TAU * 0.17);
    }

    {
        let mut atmosphere_query = transforms.p2();
        let mut atmosphere = atmosphere_query.single_mut();
        atmosphere.translation = earth_pos;
        atmosphere.rotation = Quat::from_rotation_y(sim.elapsed_days * TAU * 0.04);
    }

    {
        let mut moon_pivot_query = transforms.p3();
        let mut moon_pivot = moon_pivot_query.single_mut();
        moon_pivot.translation = earth_pos;
        moon_pivot.rotation = Quat::from_rotation_y(earth_angle * 0.15);
    }

    {
        let mut moon_query = transforms.p4();
        let mut moon = moon_query.single_mut();
        moon.translation = moon_offset;
        moon.look_at(Vec3::ZERO, Vec3::Y);
    }

    {
        let mut sun_halo_query = transforms.p5();
        let mut sun_halo = sun_halo_query.single_mut();
        sun_halo.rotation = Quat::from_rotation_y(sim.elapsed_days * TAU * 0.03);
    }
}

fn update_camera(
    sim: Res<SimulationState>,
    earth_query: Query<&GlobalTransform, With<Earth>>,
    moon_query: Query<&GlobalTransform, (With<Moon>, Without<Earth>)>,
    mut camera_query: Query<&mut Transform, (With<MainCamera>, Without<Earth>, Without<Moon>)>,
) {
    let earth = earth_query.single();
    let moon = moon_query.single();
    let mut camera = camera_query.single_mut();

    let earth_pos = earth.translation();
    let moon_pos = moon.translation();
    let to_moon = (moon_pos - earth_pos).normalize_or_zero();

    match sim.camera_mode {
        CameraMode::EarthView => {
            let camera_pos = earth_pos + to_moon * (EARTH_RADIUS + CAMERA_EARTH_SURFACE_HEIGHT);
            let horizon_up = (Vec3::Y + Vec3::new(0.15, 0.0, 0.0)).normalize();
            *camera = Transform::from_translation(camera_pos).looking_at(moon_pos, horizon_up);
        }
        CameraMode::OrbitView => {
            let center = earth_pos.lerp(Vec3::ZERO, 0.35);
            let offset = Vec3::new(18.0, 10.0, 18.0);
            *camera = Transform::from_translation(center + offset).looking_at(center, Vec3::Y);
        }
    }
}

fn update_hud(
    sim: Res<SimulationState>,
    earth_query: Query<&GlobalTransform, With<Earth>>,
    moon_query: Query<&GlobalTransform, (With<Moon>, Without<Earth>)>,
    mut text_query: Query<&mut Text, With<HudText>>,
) {
    let earth_pos = earth_query.single().translation();
    let moon_pos = moon_query.single().translation();
    let sun_dir = (-moon_pos).normalize_or_zero();
    let earth_dir = (earth_pos - moon_pos).normalize_or_zero();
    let phase_value = ((sun_dir.dot(earth_dir) + 1.0) * 0.5).clamp(0.0, 1.0);
    let phase_angle = phase_angle(earth_pos, moon_pos);
    let phase_name = phase_label(phase_angle);
    let mode = match sim.camera_mode {
        CameraMode::EarthView => "Earth view",
        CameraMode::OrbitView => "Orbit overview",
    };
    let paused = if sim.paused { "paused" } else { "running" };

    let mut text = text_query.single_mut();
    *text = Text::new(format!(
        "Moon Cycle Simulator\nView: {mode}\nTime: day {:.1} ({paused})\nSpeed: {:.1} days/sec\nVisible phase: {phase_name}\nIllumination: {:.0}%\n\nControls: V toggle view, Space pause, Up/Down speed, R reset",
        sim.elapsed_days,
        sim.days_per_second,
        phase_value * 100.0
    ));
}

fn draw_orbit_gizmos(
    mut gizmos: Gizmos,
    earth_query: Query<&GlobalTransform, With<Earth>>,
) {
    gizmos.circle(
        Isometry3d::new(Vec3::ZERO, Quat::from_rotation_x(PI / 2.0)),
        EARTH_ORBIT_RADIUS,
        Color::srgb(0.28, 0.46, 0.95),
    );

    if let Ok(earth) = earth_query.get_single() {
        gizmos.circle(
            Isometry3d::new(earth.translation(), Quat::from_rotation_x(PI / 2.0)),
            MOON_ORBIT_RADIUS,
            Color::srgb(0.85, 0.85, 0.9),
        );
        gizmos.line(Vec3::ZERO, earth.translation(), Color::srgb(1.0, 0.85, 0.4));
    }
}

fn phase_angle(earth_pos: Vec3, moon_pos: Vec3) -> f32 {
    let moon_from_earth = moon_pos - earth_pos;
    let sun_from_earth = -earth_pos;
    let moon_angle = moon_from_earth.z.atan2(moon_from_earth.x);
    let sun_angle = sun_from_earth.z.atan2(sun_from_earth.x);
    (moon_angle - sun_angle).rem_euclid(TAU)
}

fn phase_label(phase_angle: f32) -> &'static str {
    let eighth = TAU / 8.0;

    match phase_angle {
        x if x < eighth * 0.5 || x >= TAU - eighth * 0.5 => "New Moon",
        x if x < eighth * 1.5 => "Waxing Crescent",
        x if x < eighth * 2.5 => "First Quarter",
        x if x < eighth * 3.5 => "Waxing Gibbous",
        x if x < eighth * 4.5 => "Full Moon",
        x if x < eighth * 5.5 => "Waning Gibbous",
        x if x < eighth * 6.5 => "Last Quarter",
        _ => "Waning Crescent",
    }
}

fn spawn_starfield(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let star_mesh = meshes.add(Sphere::new(0.11));

    for i in 0..700 {
        let seed = i as f32 * 12.9898;
        let theta = (seed.sin() * 43_758.547).fract().abs() * TAU;
        let phi = ((seed.cos() * 9_631.417).fract().abs() * 2.0 - 1.0).acos();
        let radius = STARFIELD_RADIUS + ((seed * 0.37).sin() * 6.0);
        let position = Vec3::new(
            radius * phi.sin() * theta.cos(),
            radius * phi.cos(),
            radius * phi.sin() * theta.sin(),
        );

        let warmth = ((seed * 1.7).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        let color = Color::srgb(
            0.72 + 0.28 * warmth,
            0.76 + 0.2 * warmth,
            0.9 + 0.1 * (1.0 - warmth),
        );
        let intensity = 0.9 + ((seed * 2.1).cos() * 0.5 + 0.5) * 2.1;
        let scale = 0.4 + ((seed * 4.2).sin() * 0.5 + 0.5) * 1.1;

        commands.spawn((
            Mesh3d(star_mesh.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                emissive: color.to_linear() * intensity,
                unlit: true,
                ..default()
            })),
            Transform::from_translation(position).with_scale(Vec3::splat(scale)),
        ));
    }
}

fn generate_earth_texture(size: u32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);

    for y in 0..size {
        let v = y as f32 / (size - 1) as f32;
        let latitude = (v - 0.5) * PI;
        let polar = latitude.cos().abs();

        for x in 0..size {
            let u = x as f32 / (size - 1) as f32;
            let longitude = u * TAU;
            let bands = ((longitude * 3.0).sin() + (latitude * 5.0).cos()) * 0.5;
            let detail = ((longitude * 11.0 + latitude * 7.0).sin()
                + (longitude * 17.0 - latitude * 13.0).cos())
                * 0.25;
            let continent_mask = bands * 0.65 + detail;

            let mut color = if continent_mask > 0.18 {
                let desert = ((latitude * 6.0).cos() * 0.5 + 0.5) * (1.0 - polar);
                lerp_color(
                    [0.09, 0.33, 0.11],
                    [0.55, 0.47, 0.24],
                    desert.clamp(0.0, 1.0),
                )
            } else {
                let ocean_depth = (0.3 + 0.7 * polar).clamp(0.0, 1.0);
                lerp_color([0.02, 0.09, 0.25], [0.12, 0.4, 0.74], ocean_depth)
            };

            let ice = ((latitude.abs() - 1.0).abs() * 1.8 - 0.3).clamp(0.0, 1.0);
            if latitude.abs() > 1.05 {
                color = lerp_color(color, [0.92, 0.96, 1.0], ice);
            }

            write_pixel(&mut data, color, 255);
        }
    }

    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn generate_cloud_texture(size: u32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);

    for y in 0..size {
        let v = y as f32 / (size - 1) as f32;
        let latitude = (v - 0.5) * PI;

        for x in 0..size {
            let u = x as f32 / (size - 1) as f32;
            let longitude = u * TAU;
            let swirl = (longitude * 9.0 + latitude.sin() * 10.0).sin() * 0.5
                + (longitude * 17.0 - latitude * 8.0).cos() * 0.35
                + (longitude * 23.0 + latitude * 13.0).sin() * 0.2;
            let density = ((swirl + 0.25) * 0.9).clamp(0.0, 1.0);
            let alpha = (density * 220.0) as u8;
            write_pixel(&mut data, [1.0, 1.0, 1.0], alpha);
        }
    }

    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn generate_moon_texture(size: u32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);

    for y in 0..size {
        let v = y as f32 / (size - 1) as f32;
        let latitude = (v - 0.5) * PI;

        for x in 0..size {
            let u = x as f32 / (size - 1) as f32;
            let longitude = u * TAU;
            let crater_noise = ((longitude * 18.0).sin() + (latitude * 22.0).cos()) * 0.08
                + ((longitude * 37.0 + latitude * 9.0).sin()) * 0.06;
            let maria = ((longitude * 2.6).cos() - (latitude * 4.0).sin()) * 0.18;
            let brightness = (0.58 + crater_noise - maria).clamp(0.28, 0.82);
            write_pixel(&mut data, [brightness, brightness, brightness + 0.02], 255);
        }
    }

    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn generate_sun_texture(size: u32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let center = size as f32 * 0.5;

    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - center) / center;
            let dy = (y as f32 - center) / center;
            let r = (dx * dx + dy * dy).sqrt().clamp(0.0, 1.0);
            let flare = ((dx.atan2(dy) * 12.0).sin() * 0.5 + 0.5) * (1.0 - r);
            let corona = (1.0 - r).powf(0.35);
            let heat = (corona + flare * 0.35).clamp(0.0, 1.0);
            let color = lerp_color([1.0, 0.44, 0.08], [1.0, 0.95, 0.65], heat);
            write_pixel(&mut data, color, 255);
        }
    }

    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn lerp_color(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn write_pixel(data: &mut Vec<u8>, color: [f32; 3], alpha: u8) {
    data.push((color[0].clamp(0.0, 1.0) * 255.0) as u8);
    data.push((color[1].clamp(0.0, 1.0) * 255.0) as u8);
    data.push((color[2].clamp(0.0, 1.0) * 255.0) as u8);
    data.push(alpha);
}
