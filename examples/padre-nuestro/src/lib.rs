//! A warm, illustrated Spanish children's prayer video.

use fframes::captions::{CaptionMode, CaptionRect, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct PadreNuestroMedia, "examples/padre-nuestro/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const DURATION: f32 = 47.0;
const OUTRO_START: f32 = 40.5;
const LIKE_START: f32 = 41.05;
const SUBSCRIBE_START: f32 = 41.55;

pub struct PadreNuestroVideo {
    captions: Captions,
}

impl Default for PadreNuestroVideo {
    fn default() -> Self {
        let captions = Captions::from_media(
            "story-captions.json",
            CaptionRect::new(78.0, 1440.0, 924.0, 245.0),
        )
        .font("DM Sans", 58)
        .font_weight(500)
        .mode(CaptionMode::Karaoke)
        .active_fill(GOLD)
        .upcoming_fill(CREAM)
        .outline("#091326", 5.0);
        Self { captions }
    }
}

impl std::fmt::Debug for PadreNuestroVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PadreNuestroVideo").finish_non_exhaustive()
    }
}

impl Video for PadreNuestroVideo {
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
            AudioTrack::new("father-prayer.mp3", Second(0.0)..Eof)
                .gain_db(-19.0)
                .fade_in(2.0)
                .fade_out(2.0),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, DURATION - 0.001);
        let local = (t / DURATION).clamp(0.0, 1.0);
        let outro = t >= OUTRO_START;
        let heading = if outro {
            "CAELI KIDS"
        } else if t < 4.5 {
            "UN MOMENTO DE PAZ"
        } else {
            "PADRE NUESTRO"
        };
        let subheading = if outro {
            "QUE DIOS TE ACOMPAÑE"
        } else if t < 4.5 {
            "UNA ORACIÓN EN FAMILIA"
        } else {
            "OREMOS JUNTOS"
        };
        let image = ctx.get_image("our-father-prayer.jpg");
        let art = image.map(|image| {
            let href = image.href();
            let scale = 1.0 + local * 0.075;
            let drift_x = (t * 0.22).sin() * 10.0;
            let drift_y = (t * 0.16).sin() * 12.0;
            fframes::svgr!(<g transform={format!("translate({} {}) scale({scale}) translate(-540 -960)", 540.0 + drift_x, 960.0 + drift_y)}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" /></g>)
        }).unwrap_or_else(Svgr::empty);
        let captions = self.captions.render(&mut frame, ctx);
        let card_progress = ((t - OUTRO_START) / 0.5).clamp(0.0, 1.0);
        let card_ease = 1.0 - (1.0 - card_progress).powi(3);
        let like_progress = ((t - LIKE_START) / 0.42).clamp(0.0, 1.0);
        let like_ease = 1.0 - (1.0 - like_progress).powi(3);
        let subscribe_progress = ((t - SUBSCRIBE_START) / 0.48).clamp(0.0, 1.0);
        let subscribe_ease = 1.0 - (1.0 - subscribe_progress).powi(3);
        let card_y = (1.0 - card_ease) * 44.0;
        let like_y = (1.0 - like_ease) * 38.0;
        let like_scale = 0.84 + 0.16 * like_ease;
        let subscribe_y = (1.0 - subscribe_ease) * 42.0;
        let subscribe_scale = 0.82 + 0.18 * subscribe_ease;
        let heart_pulse = 1.0 + 0.12 * (((t - LIKE_START).max(0.0) * 7.5).sin()).max(0.0);
        let bell_motion =
            ((t - SUBSCRIBE_START).max(0.0) * 13.0).sin() * 5.0 * (1.0 - subscribe_progress);
        let twinkle = 0.2 + 0.42 * ((t * 2.2).sin()).abs();
        let twinkle_y = 360.0 + (t * 0.8).sin() * 13.0;
        let twinkle_y_2 = 520.0 + (t * 0.65).sin() * 16.0;
        let fade = if outro {
            ((DURATION - t) / 0.8).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let end_card = if outro {
            fframes::svgr!(
                <g transform={format!("translate(540 880) scale({}) translate(-540 -880) translate(0 {card_y})", 0.94 + 0.06 * card_ease)} opacity={card_progress} font-family="DM Sans" text-anchor="middle">
                    <rect x="100" y="600" width="880" height="560" rx="52" fill="#09152a" fill-opacity="0.9" stroke="#fff4df" stroke-opacity="0.5" stroke-width="3" />
                    <text x="540" y="720" font-size="39" font-weight="600" letter-spacing="2" fill={CREAM}>"GRACIAS POR REZAR"</text>
                    <text x="540" y="795" font-size="29" fill={GOLD}>"Que esta oración te llene de paz"</text>
                    <g transform={format!("translate(145 {}) scale({like_scale})", 900.0 + like_y)} opacity={like_progress}>
                        <rect width="370" height="126" rx="40" fill={GOLD} />
                        <path d="M 0 11 C 0 1 13 -3 20 6 C 27 -3 40 1 40 11 C 40 22 20 34 20 34 C 20 34 0 22 0 11 Z" transform={format!("translate(46 45) translate(20 17) scale({heart_pulse}) translate(-20 -17)")} fill="#09152a" />
                        <text x="238" y="79" font-size="30" font-weight="700" fill="#09152a">"DALE LIKE"</text>
                    </g>
                    <g transform={format!("translate(565 {}) scale({subscribe_scale})", 900.0 + subscribe_y)} opacity={subscribe_progress}>
                        <rect width="370" height="126" rx="40" fill={CREAM} />
                        <path d="M20 2 C13 2 8 8 8 16 L8 25 L4 30 L36 30 L32 25 L32 16 C32 8 27 2 20 2 Z M16 36 C18 39 22 39 24 36" transform={format!("translate(43 43) rotate({bell_motion} 20 19)")} fill="none" stroke="#09152a" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" />
                        <text x="242" y="79" font-size="26" font-weight="700" fill="#09152a">"SUSCRÍBETE"</text>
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
                        <stop offset="0" stop-color="#091326" stop-opacity="0.62" />
                        <stop offset="1" stop-color="#091326" stop-opacity="0" />
                    </linearGradient>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#0d1930" stop-opacity="0" />
                        <stop offset="1" stop-color="#0d1930" stop-opacity="0.96" />
                    </linearGradient>
                </defs>
                <rect width="1080" height="1920" fill="#101b3a" />
                {art}
                <g fill={GOLD}>
                    <path d="M0 -10 L3 -3 L10 0 L3 3 L0 10 L-3 3 L-10 0 L-3 -3 Z" transform={format!("translate(215 {twinkle_y}) rotate({})", t * 9.0)} opacity={twinkle} />
                    <path d="M0 -8 L2 -2 L8 0 L2 2 L0 8 L-2 2 L-8 0 L-2 -2 Z" transform={format!("translate(875 {twinkle_y_2}) rotate({})", t * -7.0)} opacity={0.18 + twinkle * 0.72} />
                </g>
                <rect width="1080" height="410" fill="url(#top-shade)" />
                <text x="540" y="135" text-anchor="middle" font-family="DM Sans" font-size="25" font-weight="700" letter-spacing="5" fill={GOLD}>{heading}</text>
                <text x="540" y="220" text-anchor="middle" font-family="DM Sans" font-size="48" font-weight="700" letter-spacing="2" fill={CREAM}>{subheading}</text>
                {end_card}
                <g opacity={fade}>
                    <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                    <rect x="54" y="1390" width="972" height="375" rx="44" fill="#09152a" fill-opacity="0.48" stroke="#fff4df" stroke-opacity="0.2" stroke-width="2" />
                    <path d="M116 1422 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round" />
                    {captions}
                    <text x="540" y="1840" text-anchor="middle" font-family="DM Sans" font-size="20" letter-spacing="4" fill={CREAM} opacity="0.7">"UNA ORACIÓN PARA COMPARTIR"</text>
                </g>
            </svg>
        )
    }
}
