//! Spanish illustrated story of the birth of Jesus.

use fframes::captions::{CaptionMode, CaptionRect, CaptionVerticalAlignment, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct NacimientoJesusMedia, "examples/nacimiento-jesus/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const DURATION: f32 = 59.28;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const ART: [&str; 9] = [
    "scene-01-journey.jpg",
    "scene-02-bethlehem.jpg",
    "scene-03-stable.jpg",
    "scene-04-birth.jpg",
    "scene-05-shepherds.jpg",
    "scene-06-angels.jpg",
    "scene-07-shepherds-journey.jpg",
    "scene-08-shepherds-visit.jpg",
    "scene-09-hope.jpg",
];
const TITLES: [(&str, &str); 11] = [
    ("RUMBO A BELÉN", "MARÍA Y JOSÉ"),
    ("AL LLEGAR A BELÉN", "BUSCAN REFUGIO"),
    ("UNA NOCHE SENCILLA", "UN LUGAR PARA DESCANSAR"),
    ("EN UN PESEBRE", "NACE JESÚS"),
    ("EN EL CAMPO", "LOS PASTORES CUIDAN SUS OVEJAS"),
    ("UNA GRAN NOTICIA", "EL ÁNGEL ANUNCIA EL NACIMIENTO"),
    ("LLENOS DE ALEGRÍA", "VAN A BELÉN"),
    ("JUNTO AL PESEBRE", "LOS PASTORES VISITAN A JESÚS"),
    ("UNA HISTORIA DE AMOR", "ESPERANZA PARA TODOS"),
    ("CAELI KIDS", "MÁS HISTORIAS PARA TI"),
    ("CAELI KIDS", "¡GRACIAS POR ACOMPAÑARNOS!"),
];

pub struct NacimientoJesusVideo {
    captions: Captions,
}

impl Default for NacimientoJesusVideo {
    fn default() -> Self {
        let captions = Captions::from_media(
            "story-captions.json",
            CaptionRect::new(94.0, 1436.0, 892.0, 300.0),
        )
        .font("DM Sans", 54)
        .font_weight(600)
        .mode(CaptionMode::Karaoke)
        .vertical_alignment(CaptionVerticalAlignment::Center)
        .active_fill(GOLD)
        .upcoming_fill(CREAM)
        .outline("#091326", 5.0);
        Self { captions }
    }
}

impl std::fmt::Debug for NacimientoJesusVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NacimientoJesusVideo")
            .finish_non_exhaustive()
    }
}

impl Video for NacimientoJesusVideo {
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
                .normalize_lufs(-15.0)
                .fade_in(0.12)
                .fade_out(0.8)
                .voice(),
            AudioTrack::new("father-prayer.mp3", Second(0.0)..Eof)
                .gain_db(-19.0)
                .fade_in(1.5)
                .fade_out(3.0),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, DURATION - 0.001);
        let track = self.captions.track(ctx).ok();
        let cue_index = track
            .map(|track| {
                track
                    .cues()
                    .partition_point(|cue| cue.start <= t as f64)
                    .saturating_sub(1)
            })
            .unwrap_or(0)
            .min(TITLES.len() - 1);
        let (eyebrow, title) = TITLES[cue_index];
        let art_index = cue_index.min(ART.len() - 1);
        let (scene_start, scene_end) = track.map_or((0.0, DURATION as f64), |track| {
            let start = track.cues()[cue_index].start;
            let end = track
                .cues()
                .get(cue_index + 1)
                .map_or(DURATION as f64, |next| next.start);
            (start, end)
        });
        let scene_local =
            ((t as f64 - scene_start) / (scene_end - scene_start).max(0.1)).clamp(0.0, 1.0) as f32;
        let captions = self.captions.render(&mut frame, ctx);
        let image = ctx
            .get_image(ART[art_index])
            .map(|image| storybook_art(image, scene_local))
            .unwrap_or_else(Svgr::empty);
        let transition = ((t as f64 - scene_start) / 0.35).clamp(0.0, 1.0) as f32;
        let outgoing = if cue_index > 0 && transition < 1.0 {
            ctx.get_image(ART[art_index - 1])
                .map(|image| {
                    let previous = storybook_art(image, 1.0);
                    fframes::svgr!(<g opacity={1.0 - transition}>{previous}</g>)
                })
                .unwrap_or_else(Svgr::empty)
        } else {
            Svgr::empty()
        };
        let cta = cue_index == TITLES.len() - 1;
        let cta_progress = ((t as f64 - scene_start) / 0.42).clamp(0.0, 1.0) as f32;
        let card_scale = 0.94 + cta_progress * 0.06;
        let card = if cta {
            fframes::svgr!(
                <g opacity={cta_progress} transform={format!("translate(540 476) scale({card_scale}) translate(-540 -476)")}
                    font-family="DM Sans" text-anchor="middle">
                    <rect x="110" y="282" width="860" height="388" rx="48" fill="#09152a" fill-opacity="0.92" stroke="#fff4df" stroke-opacity="0.58" stroke-width="3" />
                    <text x="540" y="372" font-size="34" font-weight="700" letter-spacing="3" fill={CREAM}>"MÁS HISTORIAS PARA TI"</text>
                    <g transform={format!("translate(160 432) scale({})", 0.86 + cta_progress.min(1.0) * 0.14)}>
                        <rect width="350" height="126" rx="36" fill={GOLD} />
                        <text x="175" y="80" font-size="31" font-weight="700" fill="#09152a">"DALE ME GUSTA"</text>
                    </g>
                    <g transform={format!("translate(570 432) scale({})", 0.86 + ((cta_progress - 0.18).max(0.0) / 0.82).clamp(0.0, 1.0) * 0.14)}>
                        <rect width="350" height="126" rx="36" fill="#d6534a" />
                        <text x="175" y="80" font-size="29" font-weight="700" fill={CREAM}>"SUSCRÍBETE"</text>
                    </g>
                </g>
            )
        } else {
            Svgr::empty()
        };
        let fade = if t > DURATION - 1.0 {
            ((DURATION - t) / 1.0).clamp(0.0, 1.0)
        } else {
            1.0
        };

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs>
                    <linearGradient id="top-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#091326" stop-opacity="0.82" />
                        <stop offset="1" stop-color="#091326" stop-opacity="0" />
                    </linearGradient>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#091326" stop-opacity="0" />
                        <stop offset="1" stop-color="#091326" stop-opacity="0.98" />
                    </linearGradient>
                </defs>
                <rect width="1080" height="1920" fill="#101b3a" />
                <g opacity={fade}>{outgoing}</g>
                <g opacity={fade * transition}>{image}</g>
                <rect width="1080" height="360" fill="url(#top-shade)" />
                <text x="540" y="120" text-anchor="middle" font-family="DM Sans" font-size="24" font-weight="700" letter-spacing="4" fill={GOLD}>{eyebrow}</text>
                <text x="540" y="224" text-anchor="middle" font-family="DM Sans" font-size="49" font-weight="700" letter-spacing="1" fill={CREAM}>{title}</text>
                <g opacity={fade}>{card}</g>
                <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                <rect x="62" y="1390" width="956" height="390" rx="42" fill="#09152a" fill-opacity="0.64" stroke="#fff4df" stroke-opacity="0.26" stroke-width="2" />
                <path d="M124 1420 H956" stroke={GOLD} stroke-opacity="0.74" stroke-width="3" stroke-linecap="round" />
                {captions}
            </svg>
        )
    }
}

fn storybook_art<'a>(image: &'a fframes::media::ImageData<'a>, local: f32) -> Svgr<'a> {
    let href = image.href();
    let scale = 1.015 + local * 0.035;
    let drift_x = (local - 0.5) * 12.0;
    let drift_y = (local - 0.5) * 14.0;
    fframes::svgr!(
        <g transform={format!("translate({drift_x} {drift_y}) translate(540 960) scale({scale}) translate(-540 -960)")}>
            <image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" />
        </g>
    )
}
