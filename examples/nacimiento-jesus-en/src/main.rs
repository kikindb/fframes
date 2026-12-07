#[cfg(all(
    not(test),
    feature = "dynamic-linking",
    any(target_os = "macos", target_os = "linux"),
    not(target_feature = "crt-static"),
))]
use fframes_dylib as _;

use fframes::cli::clap;
use fframes::{
    AudioMixOptions, EncoderOptions, LimiterOptions, RenderOptions, StaticMediaProvider, cli,
};
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig, metal::SkiaMetalCtx,
};
use nativity_of_jesus::{HEIGHT, NativityOfJesusMedia, NativityOfJesusVideo, WIDTH};
use std::process::ExitCode;

#[derive(Debug, clap::Args)]
struct VideoArgs {}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let media = NativityOfJesusMedia::prepare().expect("embedded media");
    let video = NativityOfJesusVideo::default();
    let gpu = SkiaMetalCtx::new(WIDTH, HEIGHT).expect("Metal GPU context");

    cli::new(
        &video,
        RenderOptions {
            media: Some(&media),
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[("crf", "20"), ("preset", "medium"), ("tune", "animation")]),
                ..Default::default()
            },
            audio_mix: AudioMixOptions {
                limiter: Some(LimiterOptions {
                    ceiling_db: -1.5,
                    ..Default::default()
                }),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .args(args)
    .backend(
        SkiaFFramesRenderer::new_metal(
            &gpu,
            SkiaPipelineConfig {
                concurrency_policy: SkiaPipelineConcurrencyPolicy::MaxPerformance,
                ..Default::default()
            },
        )
        .expect("Skia Metal renderer"),
    )
    .preview(fframes_native_player::cli_preview)
    .run()
}
