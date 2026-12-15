//! Bilingual Las Posadas story with independent platform layouts.
use fframes::captions::{CaptionMode, CaptionRect, CaptionVerticalAlignment, Captions};
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir};

include_media_dir!(pub struct PosadasMedia, "examples/las-posadas/media");
mod es { include!("paced_timing_es.rs"); }
mod en { include!("paced_timing_en.rs"); }

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;

#[derive(Clone, Copy, Debug)]
pub enum Language { Spanish, English }
#[derive(Clone, Copy, Debug)]
pub enum Platform { Shorts, TikTok }

pub struct Posadas {
    language: Language,
    platform: Platform,
    captions: Captions,
    starts: [f32; 15],
    duration: f32,
}

impl std::fmt::Debug for Posadas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Posadas").field("language", &self.language).field("platform", &self.platform).finish_non_exhaustive()
    }
}

impl Posadas {
    #[must_use]
    pub fn new(language: Language, platform: Platform) -> Self {
        let file = match language { Language::Spanish => "captions-paced-es.json", Language::English => "captions-paced-en.json" };
        let rect = match platform {
            Platform::TikTok => CaptionRect::new(42.0, 1140.0, 860.0, 245.0),
            Platform::Shorts => CaptionRect::new(70.0, 1350.0, 940.0, 270.0),
        };
        let captions = Captions::from_media(file, rect).font("DM Sans", 48).font_weight(500)
            .mode(CaptionMode::Karaoke).active_fill("#ffd37a").upcoming_fill("#fff4df")
            .outline("#091326", 5.0).vertical_alignment(CaptionVerticalAlignment::Center);
        let (starts, duration) = match language {
            Language::Spanish => (es::SCENE_STARTS, es::DURATION),
            Language::English => (en::SCENE_STARTS, en::DURATION),
        };
        Self { language, platform, captions, starts, duration }
    }
}

impl Video for Posadas {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> { Duration::Seconds(self.duration) }
    fn audio(&self) -> AudioMap<'_> {
        let voice = match self.language { Language::Spanish => "narration-paced-es.wav", Language::English => "narration-paced-en.wav" };
        let music = "camino-a-la-posada.mp3";
        AudioMap::from([
            AudioTrack::new(voice, Second(0.0)..Eof).normalize_lufs(-18.5).voice(),
            AudioTrack::new(music, Second(0.0)..Eof).gain_db(-22.0).fade_in(1.0).fade_out(0.55),
        ])
    }
    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, self.duration - 0.001);
        let index = self.starts.partition_point(|start| *start <= t).saturating_sub(1).min(14);
        let end = self.starts.get(index + 1).copied().unwrap_or(self.duration);
        let progress = ((t - self.starts[index]) / (end - self.starts[index]).max(0.1)).clamp(0.0, 1.0);
        let names = ["scene-01.png", "scene-02.png", "scene-03.png", "scene-04.png", "scene-05.png", "scene-13.png", "scene-06.png", "scene-07.png", "scene-08.png", "scene-09.png", "scene-14.png", "scene-10.png", "scene-11.png", "scene-15.png", "scene-12.png"];
        let Some(image) = ctx.get_image(names[index]) else { return Svgr::empty() };
        let href = image.href();
        let scale = 1.012 + 0.025 * (1.0 - (std::f32::consts::PI * progress).cos()) / 2.0;
        let transform = format!("translate(540 960) scale({scale}) translate(-540 -960)");
        let (panel_x, panel_y, panel_w, panel_h) = match self.platform {
            Platform::TikTok => (42, 1140, 860, 245),
            Platform::Shorts => (70, 1350, 940, 270),
        };
        let hook = match self.language {
            Language::Spanish => "¿QUIÉN TOCA LA PUERTA?",
            Language::English => "WHO'S AT THE DOOR?",
        };
        let title = if index == 0 { fframes::svgr!(<text x="472" y="480" text-anchor="middle" font-family="DM Sans" font-size="48" font-weight="700" fill="#fff4df" stroke="#091326" stroke-width="5" paint-order="stroke">{hook}</text>) } else { Svgr::empty() };
        let elapsed = t - self.starts[index];
        let outgoing = if index > 0 && elapsed < 0.65 {
            ctx.get_image(names[index - 1]).map(|previous| {
                let href = previous.href();
                let opacity = 1.0 - elapsed / 0.65;
                fframes::svgr!(
                    <g opacity={opacity} transform="translate(540 960) scale(1.037) translate(-540 -960)">
                        <image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice"/>
                    </g>
                )
            })
        } else { None };
        let logo = ctx.get_image("caeli-kids-logo.png").map(|image| {
            let href = image.href();
            let y = 1700;
            fframes::svgr!(
                <g opacity="0.8"><image href={href} x="455" y={y} width="170" height="170"/></g>
            )
        });
        let captions = self.captions.render(&mut frame, ctx);
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <g transform={transform}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice"/></g>
                {outgoing}
                {title}
                <rect x={panel_x} y={panel_y} width={panel_w} height={panel_h} rx="28" fill="#091326" fill-opacity="0.72"/>
                {captions}
                {logo}
            </svg>
        )
    }
}
