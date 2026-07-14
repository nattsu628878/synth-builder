use audio_engine::{query_audio_host, spawn_midi_thread, spawn_synth_thread, SharedParams, Waveform};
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

/// Phase 2: 音色を作るための選択式パラメータ一覧。数字キー1〜0で選び、Up/Downで動かす
/// （ハードウェアシンセの「select + 共有エンコーダ」方式。マウスドラッグは将来のUI拡張で追加）。
const SELECT_KEYS: [KeyCode; 10] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Digit0,
];

const PARAM_NAMES: [&str; 10] = [
    "Waveform", "Cutoff", "Resonance", "Attack", "Decay", "Sustain", "Release", "LFO Rate",
    "LFO Depth", "Gain",
];

#[derive(Resource, Default)]
struct SelectedParam(usize);

#[derive(Component)]
struct NoteText;

#[derive(Component)]
struct MidiStatusText;

struct RowRefs {
    name_text: Entity,
    value_text: Entity,
    bar_fill: Entity,
}

#[derive(Resource)]
struct ParamRows(Vec<RowRefs>);

fn main() {
    let host_info = query_audio_host();
    let shared = SharedParams::new();
    // Streamは生成したスレッドに留まる（cpal::Streamは非Send）。JoinHandleはプロセスの
    // 生存期間中スレッドを止めない限り不要なため保持しない（drop してもスレッドは動き続ける）。
    let _ = spawn_synth_thread(shared.clone());
    let _ = spawn_midi_thread(shared.clone());

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "synth-builder — Phase 3".into(),
                resolution: (560, 590).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(HostInfoResource(host_info))
        .insert_resource(SynthParams(shared))
        .insert_resource(SelectedParam::default())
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

    let mut rows: Vec<RowRefs> = Vec::with_capacity(PARAM_NAMES.len());

    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|root| {
            root.spawn((
                Text::new("Note: -"),
                TextFont {
                    font_size: 26.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                NoteText,
            ));

            root.spawn((
                Text::new("MIDI: searching..."),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.6)),
                MidiStatusText,
            ));

            for (i, name) in PARAM_NAMES.iter().enumerate() {
                let mut name_text = Entity::PLACEHOLDER;
                let mut value_text = Entity::PLACEHOLDER;
                let mut bar_fill = Entity::PLACEHOLDER;

                root.spawn(Node {
                    width: Val::Px(360.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|row| {
                    name_text = row
                        .spawn((
                            Text::new(format!("{}. {}", i + 1, name)),
                            TextFont {
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.7, 0.7, 0.7)),
                            Node {
                                width: Val::Px(110.0),
                                ..default()
                            },
                        ))
                        .id();

                    row.spawn(Node {
                        width: Val::Px(150.0),
                        height: Val::Px(14.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    })
                    .insert(BorderColor::all(Color::srgb(0.35, 0.35, 0.35)))
                    .with_children(|track| {
                        bar_fill = track
                            .spawn(Node {
                                width: Val::Percent(0.0),
                                height: Val::Percent(100.0),
                                ..default()
                            })
                            .insert(BackgroundColor(Color::srgb(0.29, 0.6, 0.4)))
                            .id();
                    });

                    value_text = row
                        .spawn((
                            Text::new(""),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.8, 0.9, 0.85)),
                        ))
                        .id();
                });

                rows.push(RowRefs {
                    name_text,
                    value_text,
                    bar_fill,
                });
            }

            root.spawn((
                Text::new("A S D F G H J K = play   |   1-0 = select param   |   Up/Down = adjust"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.55, 0.55, 0.55)),
            ));
        });

    commands.insert_resource(ParamRows(rows));
}

fn keyboard_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    params: Res<SynthParams>,
    mut selected: ResMut<SelectedParam>,
) {
    for (i, key) in SELECT_KEYS.iter().enumerate() {
        if keys.just_pressed(*key) {
            selected.0 = i;
        }
    }

    let up = keys.just_pressed(KeyCode::ArrowUp);
    let down = keys.just_pressed(KeyCode::ArrowDown);
    if up || down {
        let dir = if up { 1.0 } else { -1.0 };
        adjust_param(selected.0, &params.0, dir);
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

/// 各パラメータを選択中の方向(dir=+1/-1)へ1ステップ動かす。時間系はマルチ乗算ステップ、
/// それ以外は加算ステップ（シンセのノブでよくある挙動: 時間はログスケール、量は線形）。
fn adjust_param(index: usize, shared: &SharedParams, dir: f32) {
    match index {
        0 => {
            let cur = shared.waveform.load(Ordering::Relaxed) as i32;
            let next = (cur + dir as i32).rem_euclid(Waveform::COUNT as i32) as u32;
            shared.waveform.store(next, Ordering::Relaxed);
        }
        1 => mul_step(&shared.cutoff, dir, 1.15, 20.0, 12000.0),
        2 => add_step(&shared.resonance, dir, 0.05, 0.0, 0.95),
        3 => mul_step(&shared.attack, dir, 1.2, 0.001, 3.0),
        4 => mul_step(&shared.decay, dir, 1.2, 0.001, 3.0),
        5 => add_step(&shared.sustain, dir, 0.05, 0.0, 1.0),
        6 => mul_step(&shared.release, dir, 1.2, 0.001, 4.0),
        7 => mul_step(&shared.lfo_rate, dir, 1.15, 0.1, 15.0),
        8 => add_step(&shared.lfo_depth, dir, 0.05, 0.0, 1.0),
        9 => add_step(&shared.gain, dir, 0.05, 0.0, 1.0),
        _ => {}
    }
}

fn add_step(param: &audio_engine::AtomicF32, dir: f32, step: f32, min: f32, max: f32) {
    let v = (param.load(Ordering::Relaxed) + dir * step).clamp(min, max);
    param.store(v, Ordering::Relaxed);
}

fn mul_step(param: &audio_engine::AtomicF32, dir: f32, factor: f32, min: f32, max: f32) {
    let cur = param.load(Ordering::Relaxed);
    let v = if dir > 0.0 { cur * factor } else { cur / factor };
    param.store(v.clamp(min, max), Ordering::Relaxed);
}

/// 選択中のパラメータの表示用テキストと、バー表示用の0..1正規化値を返す。
fn param_display(index: usize, shared: &SharedParams) -> (String, f32) {
    match index {
        0 => {
            let w = Waveform::from_index(shared.waveform.load(Ordering::Relaxed));
            (
                w.name().to_string(),
                shared.waveform.load(Ordering::Relaxed) as f32 / (Waveform::COUNT - 1) as f32,
            )
        }
        1 => {
            let v = shared.cutoff.load(Ordering::Relaxed);
            (format!("{v:.0} Hz"), (v / 12000.0).clamp(0.0, 1.0))
        }
        2 => {
            let v = shared.resonance.load(Ordering::Relaxed);
            (format!("{:.0}%", v * 100.0), v)
        }
        3 => {
            let v = shared.attack.load(Ordering::Relaxed);
            (format!("{v:.3} s"), (v / 3.0).clamp(0.0, 1.0))
        }
        4 => {
            let v = shared.decay.load(Ordering::Relaxed);
            (format!("{v:.3} s"), (v / 3.0).clamp(0.0, 1.0))
        }
        5 => {
            let v = shared.sustain.load(Ordering::Relaxed);
            (format!("{:.0}%", v * 100.0), v)
        }
        6 => {
            let v = shared.release.load(Ordering::Relaxed);
            (format!("{v:.3} s"), (v / 4.0).clamp(0.0, 1.0))
        }
        7 => {
            let v = shared.lfo_rate.load(Ordering::Relaxed);
            (format!("{v:.2} Hz"), (v / 15.0).clamp(0.0, 1.0))
        }
        8 => {
            let v = shared.lfo_depth.load(Ordering::Relaxed);
            (format!("{:.0}%", v * 100.0), v)
        }
        9 => {
            let v = shared.gain.load(Ordering::Relaxed);
            (format!("{:.0}%", v * 100.0), v)
        }
        _ => (String::new(), 0.0),
    }
}

fn update_ui_system(
    params: Res<SynthParams>,
    selected: Res<SelectedParam>,
    rows: Res<ParamRows>,
    mut note_text: Query<&mut Text, With<NoteText>>,
    mut midi_text: Query<&mut Text, (With<MidiStatusText>, Without<NoteText>)>,
    mut texts: Query<&mut Text, (Without<NoteText>, Without<MidiStatusText>)>,
    mut colors: Query<&mut TextColor>,
    mut nodes: Query<&mut Node>,
) {
    let gate = params.0.gate.load(Ordering::Relaxed);
    let freq = params.0.freq.load(Ordering::Relaxed);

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

    if let Ok(mut text) = midi_text.single_mut() {
        **text = if params.0.midi_connected.load(Ordering::Relaxed) {
            "MIDI: connected".to_string()
        } else {
            "MIDI: none (keyboard A-K still works)".to_string()
        };
    }

    for (i, row) in rows.0.iter().enumerate() {
        let (value_str, fraction) = param_display(i, &params.0);

        if let Ok(mut text) = texts.get_mut(row.value_text) {
            **text = value_str;
        }
        if let Ok(mut node) = nodes.get_mut(row.bar_fill) {
            node.width = Val::Percent(fraction.clamp(0.0, 1.0) * 100.0);
        }
        if let Ok(mut color) = colors.get_mut(row.name_text) {
            *color = if i == selected.0 {
                TextColor(Color::srgb(1.0, 0.85, 0.3))
            } else {
                TextColor(Color::srgb(0.7, 0.7, 0.7))
            };
        }
    }
}
