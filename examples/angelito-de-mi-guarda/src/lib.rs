//! A calm, illustrated Spanish children's prayer for bedtime.

use fframes::captions::{CaptionMode, CaptionRect, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct AngelitoDeMiGuardaMedia, "examples/angelito-de-mi-guarda/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const DURATION: f32 = 41.0;
const OUTRO_START: f32 = 34.0;

pub struct AngelitoDeMiGuardaVideo {
    captions: Captions,
}

impl Default for AngelitoDeMiGuardaVideo {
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

impl std::fmt::Debug for AngelitoDeMiGuardaVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AngelitoDeMiGuardaVideo")
            .finish_non_exhaustive()
    }
}

impl Video for AngelitoDeMiGuardaVideo {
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
            AudioTrack::new("gentle-night.mp3", Second(0.0)..Eof)
                .gain_db(-19.0)
                .fade_in(2.0)
                .fade_out(4.0),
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
            "ÁNGEL DE MI GUARDA"
        };
        let subheading = if outro {
            "QUE DESCANSES EN PAZ"
        } else if t < 4.5 {
            "UNA ORACIÓN PARA DORMIR"
        } else {
            "DULCE COMPAÑÍA"
        };
        let image = ctx.get_image("guardian-prayer.jpg");
        let art = image.map(|image| {
            let href = image.href();
            let scale = 1.0 + local * 0.045;
            fframes::svgr!(<g transform={format!("translate(540 960) scale({scale}) translate(-540 -960)")}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" /></g>)
        }).unwrap_or_else(Svgr::empty);
        let captions = self.captions.render(&mut frame, ctx);
        let fade = if outro {
            ((DURATION - t) / 1.2).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let end_card = if outro {
            fframes::svgr!(
                <g font-family="DM Sans" text-anchor="middle">
                    <rect x="100" y="600" width="880" height="560" rx="52" fill="#09152a" fill-opacity="0.86" stroke="#fff4df" stroke-opacity="0.4" stroke-width="3" />
                    <text x="540" y="745" font-size="40" font-weight="600" letter-spacing="2" fill={CREAM}>"GRACIAS POR REZAR"</text>
                    <text x="540" y="840" font-size="30" fill={GOLD}>"Descansa bajo el cuidado de tu ángel"</text>
                    <rect x="260" y="925" width="560" height="112" rx="38" fill={GOLD} />
                    <text x="540" y="997" font-size="30" font-weight="700" fill="#09152a">"MÁS MOMENTOS DE PAZ"</text>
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
                <rect width="1080" height="410" fill="url(#top-shade)" />
                <text x="540" y="135" text-anchor="middle" font-family="DM Sans" font-size="25" font-weight="700" letter-spacing="5" fill={GOLD}>{heading}</text>
                <text x="540" y="220" text-anchor="middle" font-family="DM Sans" font-size="48" font-weight="700" letter-spacing="2" fill={CREAM}>{subheading}</text>
                {end_card}
                <g opacity={fade}>
                    <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                    <rect x="54" y="1390" width="972" height="375" rx="44" fill="#09152a" fill-opacity="0.48" stroke="#fff4df" stroke-opacity="0.2" stroke-width="2" />
                    <path d="M116 1422 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round" />
                    {captions}
                    <text x="540" y="1840" text-anchor="middle" font-family="DM Sans" font-size="20" letter-spacing="4" fill={CREAM} opacity="0.7">"UNA ORACIÓN PARA DORMIR EN PAZ"</text>
                </g>
            </svg>
        )
    }
}
