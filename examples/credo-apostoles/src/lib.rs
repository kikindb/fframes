//! Bilingual, illustrated children's video explaining the Apostles' Creed.

use fframes::captions::{CaptionMode, CaptionRect, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct ApostlesCreedMedia, "examples/credo-apostoles/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const TRANSITION: f32 = 0.5;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";

#[derive(Clone, Copy)]
pub enum Language {
    Spanish,
    English,
}

pub struct ApostlesCreedVideo {
    language: Language,
    captions: Captions,
    duration: f32,
    outro_start: f32,
    scene_starts: [f32; 10],
}

impl ApostlesCreedVideo {
    #[must_use]
    pub fn new(language: Language) -> Self {
        let caption_file = match language {
            Language::Spanish => "captions-es.json",
            Language::English => "captions-en.json",
        };
        let captions =
            Captions::from_media(caption_file, CaptionRect::new(72.0, 1430.0, 936.0, 300.0))
                .font("DM Sans", 52)
                .font_weight(500)
                .mode(CaptionMode::Karaoke)
                .active_fill(GOLD)
                .upcoming_fill(CREAM)
                .outline("#091326", 5.0);
        let (duration, outro_start, scene_starts) = match language {
            Language::Spanish => (
                55.0,
                47.7,
                [
                    0.0, 6.125, 12.25, 16.475, 20.6, 23.2, 26.925, 29.5, 35.35, 47.7,
                ],
            ),
            Language::English => (
                62.0,
                54.525,
                [
                    0.0, 6.25, 13.3, 18.875, 23.25, 26.2, 31.0, 33.95, 40.725, 54.525,
                ],
            ),
        };
        Self {
            language,
            captions,
            duration,
            outro_start,
            scene_starts,
        }
    }
}

impl std::fmt::Debug for ApostlesCreedVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApostlesCreedVideo").finish_non_exhaustive()
    }
}

impl Video for ApostlesCreedVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(self.duration)
    }

    fn audio(&self) -> AudioMap<'_> {
        let narration = match self.language {
            Language::Spanish => "narration-es.wav",
            Language::English => "narration-en.wav",
        };
        AudioMap::from([
            AudioTrack::new(narration, Second(0.0)..Eof)
                .normalize_lufs(-18.0)
                .fade_in(0.15)
                .fade_out(0.8)
                .voice(),
            AudioTrack::new("song-of-kindness.mp3", Second(0.0)..Eof)
                .gain_db(-20.0)
                .fade_in(2.0)
                .fade_out(2.0),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, self.duration - 0.001);
        let outro = t >= self.outro_start;
        let starts = self.scene_starts;
        let image_layers = [
            image_layer(
                ctx,
                "scene-01-intro.png",
                t,
                starts[0],
                starts[1] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-02-creation.png",
                t,
                starts[1] - TRANSITION,
                starts[2] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-03-nativity.png",
                t,
                starts[2] - TRANSITION,
                starts[3] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-04-teaching.png",
                t,
                starts[3] - TRANSITION,
                starts[4] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-05-cross.png",
                t,
                starts[4] - TRANSITION,
                starts[5] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-06-resurrection.png",
                t,
                starts[5] - TRANSITION,
                starts[6] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-07-ascension.png",
                t,
                starts[6] - TRANSITION,
                starts[7] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-08-community.png",
                t,
                starts[7] - TRANSITION,
                starts[8] + TRANSITION,
                TRANSITION,
            ),
            image_layer(
                ctx,
                "scene-09-hope.png",
                t,
                starts[8] - TRANSITION,
                starts[9] + TRANSITION,
                TRANSITION,
            ),
        ]
        .into_iter()
        .collect::<Vec<_>>();
        let caption_words = self
            .captions
            .words_at(t.into(), &mut frame, ctx)
            .unwrap_or_default();
        let caption_top = caption_words
            .iter()
            .map(|word| word.rect.y)
            .reduce(f64::min);
        let caption_bottom = caption_words
            .iter()
            .map(|word| word.rect.y + word.rect.height)
            .reduce(f64::max);
        let caption_shift = match (caption_top, caption_bottom) {
            (Some(top), Some(bottom)) => 1580.0 - (top + bottom) / 2.0,
            _ => 0.0,
        };
        let captions = self.captions.render(&mut frame, ctx);
        let (title, subtitle, invite, like, subscribe) = match self.language {
            Language::Spanish => (
                "EL CREDO DE LOS APÓSTOLES",
                "LO QUE CREEMOS",
                "SIGAMOS APRENDIENDO JUNTOS",
                "ME GUSTA",
                "SUSCRÍBETE",
            ),
            Language::English => (
                "THE APOSTLES' CREED",
                "WHAT WE BELIEVE",
                "LET'S KEEP LEARNING TOGETHER",
                "LIKE",
                "SUBSCRIBE",
            ),
        };
        let heading = if outro { "CAELI KIDS" } else { title };
        let subheading = if outro { invite } else { subtitle };
        let card_progress = ((t - self.outro_start) / 0.5).clamp(0.0, 1.0);
        let like_progress = ((t - self.outro_start - 0.45) / 0.4).clamp(0.0, 1.0);
        let subscribe_progress = ((t - self.outro_start - 0.8) / 0.4).clamp(0.0, 1.0);
        let card = if outro {
            fframes::svgr!(
                <g opacity={card_progress} font-family="DM Sans" text-anchor="middle">
                    <rect x="100" y="610" width="880" height="610" rx="56" fill="#09152a" fill-opacity="0.96" stroke="#fff4df" stroke-opacity="0.62" stroke-width="3" />
                    <text x="540" y="745" font-size="38" font-weight="700" letter-spacing="4" fill={GOLD}>{subheading}</text>
                    <text x="540" y="825" font-size="27" fill={CREAM}>"CAELI KIDS"</text>
                    <g opacity={like_progress} transform={format!("translate(170 930) scale({})", 0.88 + like_progress * 0.12)}>
                        <rect width="350" height="126" rx="40" fill={GOLD} />
                        <text x="175" y="80" font-size="34" font-weight="700" fill="#09152a">{like}</text>
                    </g>
                    <g opacity={subscribe_progress} transform={format!("translate(560 930) scale({})", 0.88 + subscribe_progress * 0.12)}>
                        <rect width="350" height="126" rx="40" fill={CREAM} />
                        <text x="175" y="80" font-size="31" font-weight="700" fill="#09152a">{subscribe}</text>
                    </g>
                </g>
            )
        } else {
            Svgr::empty()
        };
        let fade = if outro {
            ((self.duration - t) / 0.85).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let star = 0.25 + 0.35 * (t * 2.0).sin().abs();

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs>
                    <linearGradient id="top-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#091326" stop-opacity="0.7" />
                        <stop offset="1" stop-color="#091326" stop-opacity="0" />
                    </linearGradient>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#0d1930" stop-opacity="0" />
                        <stop offset="1" stop-color="#0d1930" stop-opacity="0.97" />
                    </linearGradient>
                </defs>
                <rect width="1080" height="1920" fill="#101b3a" />
                {image_layers}
                {if outro { fframes::svgr!(<rect width="1080" height="1920" fill="#101b3a" opacity={card_progress} />) } else { Svgr::empty() }}
                <g fill={GOLD} opacity={star}>
                    <path d="M0 -12 L3 -3 L12 0 L3 3 L0 12 L-3 3 L-12 0 L-3 -3 Z" transform={format!("translate(185 350) rotate({})", t * 8.0)} />
                    <path d="M0 -9 L2 -2 L9 0 L2 2 L0 9 L-2 2 L-9 0 L-2 -2 Z" transform={format!("translate(900 430) rotate({})", t * -6.0)} />
                </g>
                {if outro { Svgr::empty() } else { fframes::svgr!(<rect width="1080" height="340" fill="url(#top-shade)" />) }}
                <text x="540" y="125" text-anchor="middle" font-family="DM Sans" font-size="35" font-weight="700" letter-spacing="2" fill={GOLD}>{heading}</text>
                <text x="540" y="198" text-anchor="middle" font-family="DM Sans" font-size="29" font-weight="600" fill={CREAM}>{subheading}</text>
                <g opacity={fade}>
                    <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                    <rect x="54" y="1380" width="972" height="395" rx="44" fill="#09152a" fill-opacity="0.58" stroke="#fff4df" stroke-opacity="0.24" stroke-width="2" />
                    <path d="M116 1412 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round" />
                    <g transform={format!("translate(0 {caption_shift})")}>{captions}</g>
                    <text x="540" y="1840" text-anchor="middle" font-family="DM Sans" font-size="20" letter-spacing="4" fill={CREAM} opacity="0.72">"CAELI KIDS"</text>
                </g>
                {card}
            </svg>
        )
    }
}

fn image_layer<'a>(
    ctx: &FFramesContext<'a, '_>,
    name: &str,
    t: f32,
    start: f32,
    end: f32,
    transition: f32,
) -> Svgr<'a> {
    let Some(image) = ctx.get_image(name) else {
        return Svgr::empty();
    };
    let fade_in = ((t - start) / transition).clamp(0.0, 1.0);
    let fade_out = ((end - t) / transition).clamp(0.0, 1.0);
    let opacity = fade_in.min(fade_out);
    if opacity <= 0.0 {
        return Svgr::empty();
    }
    let local = (t - start).max(0.0);
    let scale = 1.0 + (local / (end - start).max(1.0)) * 0.055;
    let drift_x = (local * 0.16).sin() * 7.0;
    let drift_y = (local * 0.12).sin() * 8.0;
    let href = image.href();
    fframes::svgr!(
        <g opacity={opacity} transform={format!("translate({} {}) scale({scale}) translate(-540 -960)", 540.0 + drift_x, 960.0 + drift_y)}>
            <image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" />
        </g>
    )
}
