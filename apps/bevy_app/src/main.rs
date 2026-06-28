use audio_engine::query_audio_host;
use bevy::prelude::*;

#[derive(Resource)]
struct HostInfoResource(audio_engine::AudioHostInfo);

fn main() {
    let host_info = query_audio_host();

    App::new()
        .add_plugins(MinimalPlugins)
        .insert_resource(HostInfoResource(host_info))
        .add_systems(Startup, startup_log)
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
