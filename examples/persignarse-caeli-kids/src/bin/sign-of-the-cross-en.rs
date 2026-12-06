use fframes::cli::clap;
use fframes::{EncoderOptions, RenderOptions, StaticMediaProvider, cli};
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig, metal::SkiaMetalCtx,
};
use persignarse_caeli_kids::{HEIGHT, Language, SignOfCrossMedia, SignOfCrossVideo, WIDTH};
use std::process::ExitCode;

#[derive(Debug, clap::Args)]
struct VideoArgs {}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    render(Language::English, args)
}

fn render(language: Language, args: cli::Cli<VideoArgs>) -> ExitCode {
    let media = SignOfCrossMedia::prepare().expect("embedded media");
    let video = SignOfCrossVideo::new(language);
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
