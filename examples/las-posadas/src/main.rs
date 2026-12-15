use std::process::ExitCode;
use fframes::{cli, RenderOptions, StaticMediaProvider};
use fframes::cli::clap;
use las_posadas::{Language, Platform, Posadas, PosadasMedia};

#[derive(Clone, Copy, clap::ValueEnum)]
enum Locale { Es, En }
#[derive(Clone, Copy, clap::ValueEnum)]
enum Target { Shorts, Tiktok }
#[derive(Clone, Copy, clap::Args)]
struct VideoArgs {
    #[arg(long, value_enum, default_value_t = Locale::Es)] language: Locale,
    #[arg(long, value_enum, default_value_t = Target::Shorts)] platform: Target,
}
fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let language = match args.app.language { Locale::Es => Language::Spanish, Locale::En => Language::English };
    let platform = match args.app.platform { Target::Shorts => Platform::Shorts, Target::Tiktok => Platform::TikTok };
    let media = PosadasMedia::prepare().expect("embedded media");
    let video = Posadas::new(language, platform);
    cli::new(&video, RenderOptions { media: Some(&media), ..Default::default() }).args(args).run()
}
