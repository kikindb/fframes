//! A gentle, image-led blessing before a meal for children.

use fframes::captions::{CaptionMode, CaptionRect, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct BendicionDeLosAlimentosMedia, "examples/bendicion-de-los-alimentos/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const CREAM: &str = "#fff8e8";
const GOLD: &str = "#ffcf70";
const DURATION: f32 = 47.0;
const OUTRO_START: f32 = 42.0;

pub struct BendicionDeLosAlimentosVideo {
    captions: Captions,
}

impl Default for BendicionDeLosAlimentosVideo {
    fn default() -> Self {
        let captions = Captions::from_media(
            "story-captions.json",
            CaptionRect::new(78.0, 1435.0, 924.0, 250.0),
        )
        .font("DM Sans", 48)
        .font_weight(500)
        .mode(CaptionMode::Karaoke)
        .active_fill(GOLD)
        .upcoming_fill(CREAM)
        .outline("#293627", 5.0);
        Self { captions }
    }
}

impl std::fmt::Debug for BendicionDeLosAlimentosVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BendicionDeLosAlimentosVideo")
            .finish_non_exhaustive()
    }
}

impl Video for BendicionDeLosAlimentosVideo {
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
        let prayer_opacity = scene_opacity(t, 0.0, 11.0, 11.8);
        let sharing_opacity = scene_opacity(t, 11.0, 27.0, 27.8);
        let enjoying_opacity = scene_opacity(t, 27.0, DURATION, DURATION);
        let zoom = 1.025 + t / DURATION * 0.035;
        let drift_x = (t * 0.16).sin() * 7.0;
        let drift_y = (t * 0.12).sin() * 9.0;

        let prayer = ctx.get_image("meal-prayer.png").map(|image| {
            let href = image.href();
            fframes::svgr!(<g opacity={prayer_opacity}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" transform={format!("translate({} {}) scale({zoom}) translate(-540 -960)", 540.0 + drift_x, 960.0 + drift_y)} /></g>)
        });
        let sharing = ctx.get_image("meal-sharing.png").map(|image| {
            let href = image.href();
            fframes::svgr!(<g opacity={sharing_opacity}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" transform={format!("translate({} {}) scale({zoom}) translate(-540 -960)", 540.0 - drift_x * 0.6, 960.0 + drift_y * 0.5)} /></g>)
        });
        let enjoying = ctx.get_image("meal-enjoying.png").map(|image| {
            let href = image.href();
            fframes::svgr!(<g opacity={enjoying_opacity}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" transform={format!("translate({} {}) scale({zoom}) translate(-540 -960)", 540.0 + drift_x * 0.4, 960.0 - drift_y * 0.4)} /></g>)
        });

        let ease = |start: f32, duration: f32| {
            let x = ((t - start) / duration).clamp(0.0, 1.0);
            1.0 - (1.0 - x).powi(3)
        };
        let card_progress = ease(OUTRO_START, 0.5);
        let like_progress = ease(OUTRO_START + 0.55, 0.42);
        let subscribe_progress = ease(OUTRO_START + 1.15, 0.42);
        let card_y = (1.0 - card_progress) * 34.0;
        let like_y = (1.0 - like_progress) * 30.0;
        let subscribe_y = (1.0 - subscribe_progress) * 30.0;
        let fade = if t >= OUTRO_START {
            ((DURATION - t) / 0.9).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let captions = self.captions.render(&mut frame, ctx);
        let closing = if t >= OUTRO_START {
            fframes::svgr!(
                <g transform={format!("translate(0 {card_y})")} opacity={card_progress} font-family="DM Sans" text-anchor="middle">
                    <rect x="86" y="590" width="908" height="600" rx="56" fill="#294b3c" fill-opacity="0.96" stroke={CREAM} stroke-opacity="0.68" stroke-width="4" />
                    <text x="540" y="718" font-size="39" font-weight="700" letter-spacing="2" fill={CREAM}>"GRACIAS POR COMPARTIR"</text>
                    <text x="540" y="790" font-size="28" fill={GOLD}>"Que en cada mesa haya amor y pan"</text>
                    <g transform={format!("translate(150 {}) scale({})", 900.0 + like_y, 0.86 + 0.14 * like_progress)} opacity={like_progress}>
                        <rect width="350" height="126" rx="40" fill={GOLD} />
                        <path d="M 0 11 C 0 1 13 -3 20 6 C 27 -3 40 1 40 11 C 40 22 20 34 20 34 C 20 34 0 22 0 11 Z" transform={format!("translate(40 44) translate(20 17) scale({}) translate(-20 -17)", 1.0 + 0.12 * (((t - OUTRO_START - 0.55).max(0.0) * 7.0).sin()).max(0.0))} fill="#294b3c" />
                        <text x="222" y="79" font-size="28" font-weight="700" fill="#294b3c">"ME GUSTA"</text>
                    </g>
                    <g transform={format!("translate(580 {}) scale({})", 900.0 + subscribe_y, 0.84 + 0.16 * subscribe_progress)} opacity={subscribe_progress}>
                        <rect width="350" height="126" rx="40" fill={CREAM} />
                        <path d="M20 2 C13 2 8 8 8 16 L8 25 L4 30 L36 30 L32 25 L32 16 C32 8 27 2 20 2 Z M16 36 C18 39 22 39 24 36" transform={format!("translate(38 42) rotate({} 20 19)", ((t - OUTRO_START - 1.15).max(0.0) * 12.0).sin() * 5.0)} fill="none" stroke="#294b3c" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" />
                        <text x="224" y="79" font-size="23" font-weight="700" fill="#294b3c">"SUSCRÍBETE"</text>
                    </g>
                </g>
            )
        } else {
            Svgr::empty()
        };

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#20392e" stop-opacity="0" />
                        <stop offset="1" stop-color="#20392e" stop-opacity="0.97" />
                    </linearGradient>
                </defs>
                {prayer}
                {sharing}
                {enjoying}
                <rect width="1080" height="360" fill="#fff8e8" fill-opacity="0.58" />
                <text x="540" y="124" text-anchor="middle" font-family="DM Sans" font-size="24" font-weight="700" letter-spacing="5" fill="#54745a">"UN MOMENTO PARA DAR GRACIAS"</text>
                <text x="540" y="204" text-anchor="middle" font-family="DM Sans" font-size="48" font-weight="700" fill="#294b3c">"BENDICIÓN DE LOS ALIMENTOS"</text>
                <text x="540" y="1304" text-anchor="middle" font-family="DM Sans" font-size="25" font-weight="600" fill={CREAM} stroke="#294b3c" stroke-width="2" paint-order="stroke">"DEMOS GRACIAS POR LOS ALIMENTOS"</text>
                {closing}
                <g opacity={fade}>
                    <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                    <rect x="54" y="1390" width="972" height="390" rx="44" fill="#20392e" fill-opacity="0.52" stroke="#fff8e8" stroke-opacity="0.28" stroke-width="2" />
                    <path d="M116 1422 H964" stroke={GOLD} stroke-opacity="0.82" stroke-width="3" stroke-linecap="round" />
                    {captions}
                    <text x="540" y="1855" text-anchor="middle" font-family="DM Sans" font-size="19" letter-spacing="3" fill={CREAM} opacity="0.8">"UNA ORACIÓN ANTES DE COMER"</text>
                </g>
            </svg>
        )
    }
}

fn scene_opacity(t: f32, start: f32, hold_until: f32, fade_until: f32) -> f32 {
    if t < start || t >= fade_until {
        0.0
    } else if t < start + 0.8 {
        ((t - start) / 0.8).clamp(0.0, 1.0)
    } else if t <= hold_until {
        1.0
    } else {
        (1.0 - (t - hold_until) / (fade_until - hold_until).max(0.001)).clamp(0.0, 1.0)
    }
}
