use audio_engine::{query_audio_host, spawn_synth_thread, SharedParams};
use bevy::prelude::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;

#[derive(Resource)]
struct HostInfoResource(audio_engine::AudioHostInfo);

/// ECS(このApp)とオーディオスレッドの橋渡し。ノブ・鍵盤の入力システムはここへ書き込むだけ。
#[derive(Resource, Clone)]
struct SynthParams(Arc<SharedParams>);

/// Phase 1の鍵盤（1オクターブ、白鍵のみ）: A S D F G H J K = C4 D4 E4 F4 G4 A4 B4 C5
const KEYBOARD_NOTES: [(KeyCode, &str, f32); 8] = [
    (KeyCode::KeyA, "C4", 261.63),
    (KeyCode::KeyS, "D4", 293.66),
    (KeyCode::KeyD, "E4", 329.63),
    (KeyCode::KeyF, "F4", 349.23),
    (KeyCode::KeyG, "G4", 392.00),
    (KeyCode::KeyH, "A4", 440.00),
    (KeyCode::KeyJ, "B4", 493.88),
    (KeyCode::KeyK, "C5", 523.25),
];

const GAIN_STEP: f32 = 0.05;

#[derive(Component)]
struct NoteText;

#[derive(Component)]
struct GainText;

#[derive(Component)]
struct GainBarFill;

fn main() {
    let host_info = query_audio_host();
    let shared = SharedParams::new();
    // Streamは生成したスレッドに留まる（cpal::Streamは非Send）。JoinHandleはプロセスの
    // 生存期間中スレッドを止めない限り不要なため保持しない（drop してもスレッドは動き続ける）。
    let _ = spawn_synth_thread(shared.clone());

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "synth-builder — Phase 1".into(),
                resolution: (480, 270).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(HostInfoResource(host_info))
        .insert_resource(SynthParams(shared))
        .add_systems(Startup, (startup_log, setup_ui))
        .add_systems(Update, (keyboard_input_system, update_ui_system))
        .run();
}

fn startup_log(host_info: Res<HostInfoResource>) {
    info!(
        "audio host: {}, default output: {}",
        host_info.0.host_id,
        host_info
            .0
            .default_output_device_name
            .as_deref()
            .unwrap_or("none")
    );
}

fn setup_ui(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|root| {
            root.spawn((
                Text::new("Note: -"),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                NoteText,
            ));

            root.spawn((
                Text::new("Gain: 60%"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.9, 0.8)),
                GainText,
            ));

            root.spawn(Node {
                width: Val::Px(300.0),
                height: Val::Px(20.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            })
            .insert(BorderColor::all(Color::srgb(0.4, 0.4, 0.4)))
            .with_children(|track| {
                track
                    .spawn(Node {
                        width: Val::Percent(60.0),
                        height: Val::Percent(100.0),
                        ..default()
                    })
                    .insert(BackgroundColor(Color::srgb(0.29, 0.6, 0.4)))
                    .insert(GainBarFill);
            });

            root.spawn((
                Text::new("A S D F G H J K = play   |   Up/Down = gain"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.6)),
            ));
        });
}

fn keyboard_input_system(keys: Res<ButtonInput<KeyCode>>, params: Res<SynthParams>) {
    if keys.just_pressed(KeyCode::ArrowUp) {
        let g = (params.0.gain.load(Ordering::Relaxed) + GAIN_STEP).min(1.0);
        params.0.gain.store(g, Ordering::Relaxed);
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        let g = (params.0.gain.load(Ordering::Relaxed) - GAIN_STEP).max(0.0);
        params.0.gain.store(g, Ordering::Relaxed);
    }

    // モノフォニック: 押されている鍵の中で最後に定義順で見つかったものを鳴らす。
    let mut any_held = false;
    for (key, _name, freq) in KEYBOARD_NOTES {
        if keys.pressed(key) {
            any_held = true;
            params.0.freq.store(freq, Ordering::Relaxed);
        }
    }
    params.0.gate.store(any_held, Ordering::Relaxed);
}

fn update_ui_system(
    params: Res<SynthParams>,
    mut note_text: Query<&mut Text, (With<NoteText>, Without<GainText>)>,
    mut gain_text: Query<&mut Text, (With<GainText>, Without<NoteText>)>,
    mut gain_bar: Query<&mut Node, With<GainBarFill>>,
) {
    let gate = params.0.gate.load(Ordering::Relaxed);
    let freq = params.0.freq.load(Ordering::Relaxed);
    let gain = params.0.gain.load(Ordering::Relaxed);

    if let Ok(mut text) = note_text.single_mut() {
        **text = if gate {
            let name = KEYBOARD_NOTES
                .iter()
                .find(|(_, _, f)| (*f - freq).abs() < 0.01)
                .map(|(_, name, _)| *name)
                .unwrap_or("?");
            format!("Note: {name} ({freq:.1} Hz)")
        } else {
            "Note: -".to_string()
        };
    }

    if let Ok(mut text) = gain_text.single_mut() {
        **text = format!("Gain: {:.0}%", gain * 100.0);
    }

    if let Ok(mut node) = gain_bar.single_mut() {
        node.width = Val::Percent(gain * 100.0);
    }
}
