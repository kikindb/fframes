//! Bilingual, illustrated children's story about the baby Moses.

use fframes::captions::{CaptionMode, CaptionRect, CaptionVerticalAlignment, Captions};
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir};

include_media_dir!(pub struct BabyMosesMedia, "examples/baby-moses-story/media");
mod es_timing { include!("generated_timing_es.rs"); }
mod en_timing { include!("generated_timing_en.rs"); }

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const TRANSITION: f32 = 0.45;

#[derive(Clone, Copy)]
pub enum Language { Spanish, English }

pub struct BabyMosesStory {
    language: Language,
    captions: Captions,
    scene_starts: [f32; 10],
    duration: f32,
    like_start: f32,
    subscribe_start: f32,
}

impl BabyMosesStory {
    #[must_use]
    pub fn new(language: Language) -> Self {
        let caption_file = match language { Language::Spanish => "captions-es.json", Language::English => "captions-en.json" };
        let captions = Captions::from_media(caption_file, CaptionRect::new(70.0, 1380.0, 940.0, 390.0))
            .font("DM Sans", 54).font_weight(500).mode(CaptionMode::Karaoke)
            .active_fill(GOLD).upcoming_fill(CREAM).outline("#091326", 5.0)
            .vertical_alignment(CaptionVerticalAlignment::Center);
        let (scene_starts, duration, like_start, subscribe_start) = match language {
            Language::Spanish => (es_timing::SCENE_STARTS, es_timing::DURATION, es_timing::LIKE_START, es_timing::SUBSCRIBE_START),
            Language::English => (en_timing::SCENE_STARTS, en_timing::DURATION, en_timing::LIKE_START, en_timing::SUBSCRIBE_START),
        };
        Self { language, captions, scene_starts, duration, like_start, subscribe_start }
    }
}

impl std::fmt::Debug for BabyMosesStory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("BabyMosesStory").finish_non_exhaustive() }
}

impl Video for BabyMosesStory {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> { Duration::Seconds(self.duration) }

    fn audio(&self) -> AudioMap<'_> {
        let narration = match self.language { Language::Spanish => "narration-es.wav", Language::English => "narration-en.wav" };
        AudioMap::from([
            AudioTrack::new(narration, Second(0.0)..Eof).normalize_lufs(-18.0).fade_in(0.12).fade_out(0.8).voice(),
            AudioTrack::new("father-prayer.mp3", Second(0.0)..Eof).gain_db(-20.0).fade_in(1.5).fade_out(2.2),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, self.duration - 0.001);
        let starts = self.scene_starts;
        let outro = t >= starts[9];
        let scene = starts[..9].partition_point(|start| *start <= t).saturating_sub(1).min(8);
        let next = if scene < 8 { starts[scene + 1] } else { starts[9] };
        let local = ((t - starts[scene]) / (next - starts[scene]).max(0.1)).clamp(0.0, 1.0);
        let names = ["scene-01-baby.png", "scene-02-decree.png", "scene-03-hide.png", "scene-04-basket.png", "scene-05-river.png", "scene-06-miriam.png", "scene-07-discovery.png", "scene-08-reunion.png", "scene-09-growing.png"];
        let titles = match self.language {
            Language::Spanish => ["MOISÉS", "EL FARAÓN", "UNA FAMILIA VALIENTE", "UNA CANASTA DE JUNCO", "EN EL RÍO NILO", "MIRIAM OBSERVA", "LA HIJA DEL FARAÓN", "UN REENCUENTRO", "MOISÉS CRECE"],
            Language::English => ["BABY MOSES", "PHARAOH'S ORDER", "A BRAVE FAMILY", "A REED BASKET", "ON THE NILE", "MIRIAM WATCHES", "PHARAOH'S DAUGHTER", "A FAMILY REUNITED", "MOSES GROWS UP"],
        };
        let art_opacity = if scene == 0 { (t / TRANSITION).clamp(0.0, 1.0) } else { ((t - starts[scene] + TRANSITION) / (2.0 * TRANSITION)).clamp(0.0, 1.0) };
        let scale = 1.015 + local * 0.028;
        let drift_x = (local - 0.5) * 14.0;
        let drift_y = ((local * std::f32::consts::PI).sin() - 0.5) * 10.0;
        let previous_art = if scene > 0 && t < starts[scene] + TRANSITION {
            image_layer(ctx, names[scene - 1], 1.0 - art_opacity, 1.0 + local * 0.018, -drift_x, drift_y * 0.5)
        } else { Svgr::empty() };
        let current_art = image_layer(ctx, names[scene], art_opacity, scale, drift_x, drift_y);
        let art_layers = vec![previous_art, current_art];
        let captions = self.captions.render(&mut frame, ctx);
        let (headline, like, subscribe) = match self.language {
            Language::Spanish => ("UNA HISTORIA DE LA BIBLIA", "DALE ME GUSTA", "SUSCRÍBETE"),
            Language::English => ("A STORY FROM THE BIBLE", "LIKE", "SUBSCRIBE"),
        };
        let title = if outro { "CAELI KIDS" } else { titles[scene] };
        let eyebrow = if outro { "MÁS HISTORIAS PARA TI" } else { headline };
        let like_progress = ((t - self.like_start) / 0.42).clamp(0.0, 1.0);
        let subscribe_progress = ((t - self.subscribe_start) / 0.42).clamp(0.0, 1.0);
        let card_progress = ((t - starts[9]) / 0.5).clamp(0.0, 1.0);
        let card = if outro { fframes::svgr!(
            <g opacity={card_progress} font-family="DM Sans" text-anchor="middle">
                <rect x="110" y="515" width="860" height="650" rx="56" fill="#09152a" fill-opacity="0.96" stroke={CREAM} stroke-opacity="0.6" stroke-width="3"/>
                <text x="540" y="655" font-size="34" font-weight="700" letter-spacing="2" fill={GOLD}>{eyebrow}</text>
                <text x="540" y="740" font-size="42" font-weight="700" fill={CREAM}>{title}</text>
                <g opacity={like_progress} transform={format!("translate(165 860) scale({})", 0.88 + like_progress * 0.12)}><rect width="350" height="132" rx="38" fill={GOLD}/><text x="175" y="83" font-size="32" font-weight="700" fill="#09152a">{like}</text></g>
                <g opacity={subscribe_progress} transform={format!("translate(565 860) scale({})", 0.88 + subscribe_progress * 0.12)}><rect width="350" height="132" rx="38" fill={CREAM}/><text x="175" y="83" font-size="29" font-weight="700" fill="#09152a">{subscribe}</text></g>
            </g>
        ) } else { Svgr::empty() };
        let fade = ((self.duration - t) / 0.9).clamp(0.0, 1.0);
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs><linearGradient id="shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0.78"/><stop offset="1" stop-color="#091326" stop-opacity="0"/></linearGradient><linearGradient id="foot" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0"/><stop offset="1" stop-color="#091326" stop-opacity="0.9"/></linearGradient></defs>
                <rect width="1080" height="1920" fill="#101b3a"/>{art_layers}
                {if outro { fframes::svgr!(<rect width="1080" height="1920" fill="#101b3a" opacity={card_progress}/>) } else { Svgr::empty() }}
                <rect width="1080" height="340" fill="url(#shade)"/>
                <text x="540" y="108" text-anchor="middle" font-family="DM Sans" font-size="24" font-weight="700" letter-spacing="4" fill={GOLD}>{eyebrow}</text>
                <text x="540" y="204" text-anchor="middle" font-family="DM Sans" font-size="54" font-weight="700" fill={CREAM}>{title}</text>
                <g opacity={fade}><rect x="0" y="1260" width="1080" height="660" fill="url(#foot)"/><rect x="62" y="1370" width="956" height="400" rx="42" fill="#09152a" fill-opacity="0.74" stroke={CREAM} stroke-opacity="0.28" stroke-width="2"/><path d="M120 1400 H960" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round"/>{captions}<text x="540" y="1842" text-anchor="middle" font-family="DM Sans" font-size="20" letter-spacing="4" fill={CREAM} opacity="0.72">{"CAELI KIDS"}</text></g>
                {card}
            </svg>
        )
    }
}

fn image_layer<'a>(ctx: &FFramesContext<'a, '_>, name: &str, opacity: f32, scale: f32, drift_x: f32, drift_y: f32) -> Svgr<'a> {
    if opacity <= 0.0 { return Svgr::empty(); }
    let Some(image) = ctx.get_image(name) else { return Svgr::empty(); };
    let href = image.href();
    fframes::svgr!(<g opacity={opacity} transform={format!("translate({drift_x} {drift_y}) translate(540 960) scale({scale}) translate(-540 -960)")}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice"/></g>)
}
