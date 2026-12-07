#[cfg(all(
    not(test),
    feature = "dynamic-linking",
    any(target_os = "macos", target_os = "linux"),
    not(target_feature = "crt-static"),
))]
use fframes_dylib as _;

use credo_apostoles::{ApostlesCreedMedia, ApostlesCreedVideo, HEIGHT, Language, WIDTH};
use fframes::cli::clap;
use fframes::{EncoderOptions, RenderOptions, StaticMediaProvider, cli};
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig, metal::SkiaMetalCtx,
};
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum CliLanguage {
    Spanish,
    English,
}

#[derive(Debug, Clone, clap::Args)]
struct VideoArgs {
    #[arg(long, value_enum, default_value_t = CliLanguage::Spanish)]
    language: CliLanguage,
}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let language = match args.app.language {
        CliLanguage::Spanish => Language::Spanish,
        CliLanguage::English => Language::English,
    };
    let media = ApostlesCreedMedia::prepare().expect("embedded media");
    let video = ApostlesCreedVideo::new(language);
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
