//! Bilingual, illustrated children's video teaching the sign of the cross.

use fframes::captions::{CaptionMode, CaptionRect, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct SignOfCrossMedia, "examples/persignarse-caeli-kids/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const DURATION: f32 = 47.0;
const OUTRO_START: f32 = 39.0;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";

#[derive(Clone, Copy)]
pub enum Language {
    Spanish,
    English,
}

pub struct SignOfCrossVideo {
    language: Language,
    captions: Captions,
}

impl SignOfCrossVideo {
    #[must_use]
    pub fn new(language: Language) -> Self {
        let caption_file = match language {
            Language::Spanish => "captions-es.json",
            Language::English => "captions-en.json",
        };
        let captions =
            Captions::from_media(caption_file, CaptionRect::new(78.0, 1440.0, 924.0, 320.0))
                .font("DM Sans", 58)
                .font_weight(500)
                .mode(CaptionMode::Karaoke)
                .active_fill(GOLD)
                .upcoming_fill(CREAM)
                .outline("#091326", 5.0);
        Self { language, captions }
    }
}

impl std::fmt::Debug for SignOfCrossVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignOfCrossVideo").finish_non_exhaustive()
    }
}

impl Video for SignOfCrossVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(DURATION)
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
        let t = frame.seconds().clamp(0.0, DURATION - 0.001);
        let image_layers = [
            image_layer(ctx, "scene-01-intro.jpg", t, 0.0, 8.2, 0.65),
            image_layer(ctx, "scene-02-step-01-forehead.jpg", t, 7.7, 12.3, 0.65),
            image_layer(ctx, "scene-03-step-02-chest.jpg", t, 11.8, 15.7, 0.65),
            image_layer(
                ctx,
                "scene-04-step-03-left-shoulder.jpg",
                t,
                15.2,
                18.8,
                0.65,
            ),
            image_layer(
                ctx,
                "scene-05-step-04-right-shoulder.jpg",
                t,
                18.3,
                22.9,
                0.65,
            ),
            image_layer(ctx, "scene-06-step-05-amen.jpg", t, 22.4, 27.2, 0.65),
            image_layer(ctx, "scene-07-closing.jpg", t, 26.7, DURATION, 0.65),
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
            (Some(top), Some(bottom)) => 1577.5 - (top + bottom) / 2.0,
            _ => 0.0,
        };
        let captions = self.captions.render(&mut frame, ctx);
        let outro = t >= OUTRO_START;
        let (title, subtitle, card_message, like, subscribe) = match self.language {
            Language::Spanish => (
                "APRENDE A PERSIGNARTE",
                "UN GESTO DE FE Y AMOR",
                "GRACIAS POR APRENDER CON NOSOTROS",
                "ME GUSTA",
                "SUSCRÍBETE",
            ),
            Language::English => (
                "LEARN THE SIGN OF THE CROSS",
                "A GESTURE OF FAITH AND LOVE",
                "THANKS FOR LEARNING WITH US",
                "LIKE",
                "SUBSCRIBE",
            ),
        };
        let heading = if outro { "CAELI KIDS" } else { title };
        let subheading = if outro { card_message } else { subtitle };
        let fade = if outro {
            ((DURATION - t) / 0.9).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let card_progress = ((t - OUTRO_START) / 0.55).clamp(0.0, 1.0);
        let card_y = (1.0 - card_progress).powi(3) * 26.0;
        let button_pop = 0.92 + 0.08 * card_progress;
        let card = if outro {
            fframes::svgr!(
                <g opacity={card_progress} transform={format!("translate(0 {card_y})")}
                   font-family="DM Sans" text-anchor="middle">
                    <rect x="90" y="1120" width="900" height="500" rx="52" fill="#09152a" fill-opacity="0.91" stroke="#fff4df" stroke-opacity="0.55" stroke-width="3" />
                    <text x="540" y="1235" font-size="31" font-weight="700" letter-spacing="4" fill={GOLD}>"CAELI KIDS"</text>
                    <text x="540" y="1320" font-size="30" font-weight="600" fill={CREAM}>{subheading}</text>
                    <g transform={format!("translate(190 1390) scale({button_pop})")}>
                        <rect width="330" height="112" rx="36" fill={GOLD} />
                        <text x="165" y="70" font-size="32" font-weight="700" fill="#09152a">{like}</text>
                    </g>
                    <g transform={format!("translate(560 1390) scale({button_pop})")}>
                        <rect width="330" height="112" rx="36" fill={CREAM} />
                        <text x="165" y="70" font-size="29" font-weight="700" fill="#09152a">{subscribe}</text>
                    </g>
                </g>
            )
        } else {
            Svgr::empty()
        };

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs>
                    <linearGradient id="top-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#091326" stop-opacity="0.66" />
                        <stop offset="1" stop-color="#091326" stop-opacity="0" />
                    </linearGradient>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#0d1930" stop-opacity="0" />
                        <stop offset="1" stop-color="#0d1930" stop-opacity="0.96" />
                    </linearGradient>
                </defs>
                <rect width="1080" height="1920" fill="#101b3a" />
                {image_layers}
                <rect width="1080" height="360" fill="url(#top-shade)" />
                <text x="540" y="130" text-anchor="middle" font-family="DM Sans" font-size="38" font-weight="700" letter-spacing="2" fill={GOLD}>{heading}</text>
                <text x="540" y="205" text-anchor="middle" font-family="DM Sans" font-size="30" font-weight="600" letter-spacing="1" fill={CREAM}>{subheading}</text>
                <g opacity={fade}>
                    <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                    <rect x="54" y="1390" width="972" height="375" rx="44" fill="#09152a" fill-opacity="0.5" stroke="#fff4df" stroke-opacity="0.23" stroke-width="2" />
                    <path d="M116 1422 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round" />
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
    let scale = 1.0 + (local / (end - start).max(1.0)) * 0.07;
    let drift_x = (local * 0.19).sin() * 9.0;
    let drift_y = (local * 0.14).sin() * 12.0;
    let href = image.href();
    fframes::svgr!(
        <g opacity={opacity} transform={format!("translate({} {}) scale({scale}) translate(-540 -960)", 540.0 + drift_x, 960.0 + drift_y)}>
            <image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" />
        </g>
    )
}
