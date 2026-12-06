//! A warm, illustrated Spanish children's video about the Hail Mary.

use fframes::captions::{CaptionMode, CaptionRect, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct AveMariaPrayerMedia, "examples/ave-maria-prayer/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const DURATION: f32 = 52.0;
const SCENE_ONE_END: f32 = 15.0;
const SCENE_TWO_END: f32 = 37.0;
const OUTRO_START: f32 = 39.2;
const LIKE_START: f32 = 42.1;
const SUBSCRIBE_START: f32 = 43.45;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const SCENES: [&str; 3] = [
    "scene-01-introduction.png",
    "scene-02-prayer.png",
    "scene-03-closing.png",
];

pub struct AveMariaPrayerVideo {
    captions: Captions,
}

impl Default for AveMariaPrayerVideo {
    fn default() -> Self {
        let captions = Captions::from_media(
            "story-captions.json",
            CaptionRect::new(78.0, 1410.0, 924.0, 330.0),
        )
        .font("DM Sans", 58)
        .font_weight(500)
        .mode(CaptionMode::Karaoke)
        .line_height(1.08)
        .active_fill(GOLD)
        .upcoming_fill(CREAM)
        .outline("#091326", 5.0);
        Self { captions }
    }
}

impl std::fmt::Debug for AveMariaPrayerVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AveMariaPrayerVideo")
            .finish_non_exhaustive()
    }
}

impl Video for AveMariaPrayerVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(DURATION)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([
            AudioTrack::new("narration.wav", Second(0.0)..Eof)
                .normalize_lufs(-18.0)
                .fade_in(0.15)
                .fade_out(0.8)
                .voice(),
            AudioTrack::new("ave-maria.mp3", Second(0.0)..Eof)
                .gain_db(-24.0)
                .fade_in(2.0)
                .fade_out(2.0),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, DURATION - 0.001);
        let starts = [0.0, SCENE_ONE_END, SCENE_TWO_END];
        let ends = [SCENE_ONE_END, SCENE_TWO_END, DURATION];
        let draw = |index: usize, opacity: f32| -> Svgr<'a> {
            let Some(image) = ctx.get_image(SCENES[index]) else {
                return Svgr::empty();
            };
            let href = image.href();
            let local = ((t - starts[index]) / (ends[index] - starts[index])).clamp(0.0, 1.0);
            let scale = 1.0 + local * 0.065;
            let drift_x = (t * 0.18 + index as f32).sin() * 9.0;
            let drift_y = (t * 0.14 + index as f32).sin() * 11.0;
            fframes::svgr!(
                <g opacity={opacity}>
                    <g transform={format!("translate({} {}) scale({scale}) translate(-540 -960)", 540.0 + drift_x, 960.0 + drift_y)}>
                        <image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" />
                    </g>
                </g>
            )
        };
        let scene_one_mix = ((t - (SCENE_ONE_END - 0.8)) / 0.8).clamp(0.0, 1.0);
        let scene_two_mix = ((t - (SCENE_TWO_END - 0.8)) / 0.8).clamp(0.0, 1.0);
        let art = if t < SCENE_ONE_END - 0.8 {
            draw(0, 1.0)
        } else if t < SCENE_ONE_END {
            fframes::svgr!(<g>{draw(0, 1.0 - scene_one_mix)}{draw(1, scene_one_mix)}</g>)
        } else if t < SCENE_TWO_END - 0.8 {
            draw(1, 1.0)
        } else if t < SCENE_TWO_END {
            fframes::svgr!(<g>{draw(1, 1.0 - scene_two_mix)}{draw(2, scene_two_mix)}</g>)
        } else {
            draw(2, 1.0)
        };

        let opening_title = t < 4.5;
        let captions = self.captions.render(&mut frame, ctx);
        let card_progress = ((t - OUTRO_START) / 0.55).clamp(0.0, 1.0);
        let card_ease = 1.0 - (1.0 - card_progress).powi(3);
        let like_progress = ((t - LIKE_START) / 0.4).clamp(0.0, 1.0);
        let subscribe_progress = ((t - SUBSCRIBE_START) / 0.45).clamp(0.0, 1.0);
        let like_pulse = 1.0 + 0.1 * (((t - LIKE_START).max(0.0) * 7.0).sin()).max(0.0);
        let bell_swing = ((t - SUBSCRIBE_START).max(0.0) * 13.0).sin() * 5.0;
        let card_y = (1.0 - card_ease) * 44.0;
        let like_y = (1.0 - like_progress) * 35.0;
        let subscribe_y = (1.0 - subscribe_progress) * 35.0;
        let end_card = if t >= OUTRO_START {
            fframes::svgr!(
                <g opacity={card_progress} transform={format!("translate(540 880) scale({}) translate(-540 -880) translate(0 {card_y})", 0.95 + 0.05 * card_ease)} font-family="DM Sans" text-anchor="middle">
                    <rect x="100" y="590" width="880" height="600" rx="52" fill="#09152a" fill-opacity="0.91" stroke="#fff4df" stroke-opacity="0.58" stroke-width="3" />
                    <text x="540" y="715" font-size="38" font-weight="700" letter-spacing="2" fill={CREAM}>"GRACIAS POR REZAR"</text>
                    <text x="540" y="790" font-size="29" fill={GOLD}>"Que María acompañe a tu familia"</text>
                    <g opacity={like_progress} transform={format!("translate(145 {}) scale({like_pulse})", 900.0 + like_y)}>
                        <rect width="370" height="126" rx="40" fill={GOLD} />
                        <path d="M 0 11 C 0 1 13 -3 20 6 C 27 -3 40 1 40 11 C 40 22 20 34 20 34 C 20 34 0 22 0 11 Z" transform="translate(66 45)" fill="#09152a" />
                        <text x="245" y="79" font-size="27" font-weight="700" fill="#09152a">"ME GUSTA"</text>
                    </g>
                    <g opacity={subscribe_progress} transform={format!("translate(565 {})", 900.0 + subscribe_y)}>
                        <rect width="370" height="126" rx="40" fill={CREAM} />
                        <path d="M20 2 C13 2 8 8 8 16 L8 25 L4 30 L36 30 L32 25 L32 16 C32 8 27 2 20 2 Z M16 36 C18 39 22 39 24 36" transform={format!("translate(48 42) rotate({bell_swing} 20 19)")} fill="none" stroke="#09152a" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" />
                        <text x="244" y="79" font-size="22" font-weight="700" fill="#09152a">"SUSCRÍBETE"</text>
                    </g>
                </g>
            )
        } else {
            Svgr::empty()
        };

        let bottom_fade = if t >= DURATION - 0.8 {
            ((DURATION - t) / 0.8).clamp(0.0, 1.0)
        } else {
            1.0
        };
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs>
                    <linearGradient id="top-shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0.66" /><stop offset="1" stop-color="#091326" stop-opacity="0" /></linearGradient>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0d1930" stop-opacity="0" /><stop offset="1" stop-color="#0d1930" stop-opacity="0.96" /></linearGradient>
                </defs>
                <rect width="1080" height="1920" fill="#101b3a" />
                {art}
                <rect width="1080" height="400" fill="url(#top-shade)" />
                <text x="540" y="132" text-anchor="middle" font-family="DM Sans" font-size="25" font-weight="700" letter-spacing="5" fill={GOLD}>{if t >= OUTRO_START { "CAELI KIDS" } else if opening_title { "UN MOMENTO DE PAZ" } else { "UNA ORACIÓN EN FAMILIA" }}</text>
                <text x="540" y="218" text-anchor="middle" font-family="DM Sans" font-size="48" font-weight="700" letter-spacing="2" fill={CREAM}>{if t >= OUTRO_START { "QUE MARÍA TE ACOMPAÑE" } else if opening_title { "AVE MARÍA" } else { "OREMOS JUNTOS" }}</text>
                {end_card}
                <g opacity={bottom_fade}>
                    <rect x="0" y="1300" width="1080" height="620" fill="url(#caption-shade)" />
                    <rect x="54" y="1390" width="972" height="375" rx="44" fill="#09152a" fill-opacity="0.52" stroke="#fff4df" stroke-opacity="0.22" stroke-width="2" />
                    <path d="M116 1422 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round" />
                    {captions}
                    <text x="540" y="1840" text-anchor="middle" font-family="DM Sans" font-size="20" letter-spacing="4" fill={CREAM} opacity="0.74">"UNA ORACIÓN PARA COMPARTIR"</text>
                </g>
            </svg>
        )
    }
}
