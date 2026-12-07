//! Bilingual, illustrated children's story about the baby Moses.

use fframes::captions::{CaptionMode, CaptionRect, CaptionVerticalAlignment, Captions};
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir};

include_media_dir!(pub struct BabyMosesMedia, "examples/baby-moses-story-tiktok/media");
mod es_timing { include!("generated_timing_es.rs"); }
mod en_timing { include!("generated_timing_en.rs"); }

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const TRANSITION: f32 = 0.45;

#[derive(Clone, Copy)]
pub enum Language { Spanish, English }

pub struct BabyMosesTikTok {
    language: Language,
    captions: Captions,
    scene_starts: [f32; 11],
    duration: f32,
    subscribe_start: f32,
}

impl BabyMosesTikTok {
    #[must_use]
    pub fn new(language: Language) -> Self {
        let caption_file = match language { Language::Spanish => "captions-es.json", Language::English => "captions-en.json" };
        let captions = Captions::from_media(caption_file, CaptionRect::new(42.0, 1140.0, 860.0, 245.0))
            .font("DM Sans", 48).font_weight(500).mode(CaptionMode::Karaoke)
            .active_fill(GOLD).upcoming_fill(CREAM).outline("#091326", 5.0)
            .vertical_alignment(CaptionVerticalAlignment::Center);
        let (scene_starts, duration, subscribe_start) = match language {
            Language::Spanish => (es_timing::SCENE_STARTS, es_timing::DURATION, es_timing::SUBSCRIBE_START),
            Language::English => (en_timing::SCENE_STARTS, en_timing::DURATION, en_timing::SUBSCRIBE_START),
        };
        Self { language, captions, scene_starts, duration, subscribe_start }
    }
}

impl std::fmt::Debug for BabyMosesTikTok {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("BabyMosesTikTok").finish_non_exhaustive() }
}

impl Video for BabyMosesTikTok {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> { Duration::Seconds(self.duration) }

    fn audio(&self) -> AudioMap<'_> {
        let narration = match self.language { Language::Spanish => "narration-es.wav", Language::English => "narration-en.wav" };
        AudioMap::from([
            AudioTrack::new(narration, Second(0.0)..Eof).normalize_lufs(-18.5).gain_db(-0.3).fade_in(0.12).fade_out(0.8).voice(),
            AudioTrack::new("father-prayer.mp3", Second(0.0)..Eof).gain_db(-22.0).fade_in(1.5).fade_out(2.2),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, self.duration - 0.001);
        let starts = self.scene_starts;
        let outro = t >= starts[10];
        let scene = starts[..10].partition_point(|start| *start <= t).saturating_sub(1).min(9);
        let next = if scene < 9 { starts[scene + 1] } else { starts[10] };
        let local = ((t - starts[scene]) / (next - starts[scene]).max(0.1)).clamp(0.0, 1.0);
        let names = ["scene-01-hook.png", "scene-02-birth.png", "scene-02-decree.png", "scene-03-hide.png", "scene-04-basket.png", "scene-05-river.png", "scene-06-miriam.png", "scene-07-discovery.png", "scene-08-reunion.png", "scene-09-growing.png"];
        let titles = match self.language {
            Language::Spanish => ["¿UN BEBÉ DEL NILO EN UN PALACIO?", "NACE MOISÉS", "LA ORDEN DEL FARAÓN", "SU MAMÁ LO CUIDA", "PREPARA UNA CANASTA", "EL RÍO NILO", "MIRIAM OBSERVA", "LO ENCUENTRAN", "VUELVE CON SU MAMÁ", "MOISÉS CRECE"],
            Language::English => ["A BABY FROM THE NILE… TO A PALACE?", "MOSES IS BORN", "PHARAOH'S ORDER", "HIS MOTHER HIDES HIM", "A REED BASKET", "THE NILE RIVER", "MIRIAM WATCHES", "HE IS FOUND", "BACK WITH HIS MOTHER", "MOSES GROWS UP"],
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
        let (headline, subscribe) = match self.language {
            Language::Spanish => ("UNA HISTORIA DE LA BIBLIA", "SEGUINOS"),
            Language::English => ("MORE STORIES FOR YOU", "FOLLOW CAELI KIDS"),
        };
        let title = if outro { "CAELI KIDS" } else { titles[scene] };
        let eyebrow = if outro { "MÁS HISTORIAS PARA TI" } else { headline };
        let subscribe_progress = ((t - self.subscribe_start) / 0.42).clamp(0.0, 1.0);
        let card_progress = ((t - starts[10]) / 0.5).clamp(0.0, 1.0);
        let card = if outro { fframes::svgr!(
            <g opacity={card_progress} font-family="DM Sans" text-anchor="middle">
                <rect x="42" y="515" width="860" height="600" rx="56" fill="#09152a" fill-opacity="0.96" stroke={CREAM} stroke-opacity="0.6" stroke-width="3"/>
                <text x="540" y="655" font-size="34" font-weight="700" letter-spacing="2" fill={GOLD}>{eyebrow}</text>
                <text x="540" y="740" font-size="42" font-weight="700" fill={CREAM}>{title}</text>
                <g opacity={subscribe_progress} transform={format!("translate(297 860) scale({})", 0.88 + subscribe_progress * 0.12)}><rect width="350" height="132" rx="38" fill={GOLD}/><text x="175" y="83" font-size="29" font-weight="700" fill="#09152a">{subscribe}</text></g>
            </g>
        ) } else { Svgr::empty() };
        let fade = ((self.duration - t) / 0.9).clamp(0.0, 1.0);
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs><linearGradient id="shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0.78"/><stop offset="1" stop-color="#091326" stop-opacity="0"/></linearGradient><linearGradient id="foot" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0"/><stop offset="1" stop-color="#091326" stop-opacity="0.9"/></linearGradient></defs>
                <rect width="1080" height="1920" fill="#101b3a"/>{art_layers}
                {if outro { fframes::svgr!(<rect width="1080" height="1920" fill="#101b3a" opacity={card_progress}/>) } else { Svgr::empty() }}
                <rect width="1080" height="340" fill="url(#shade)"/>
                <g opacity={if outro { 0.0 } else { 1.0 }}><text x="470" y="398" text-anchor="middle" font-family="DM Sans" font-size="22" font-weight="700" letter-spacing="3" fill={GOLD}>{eyebrow}</text><text x="470" y="500" text-anchor="middle" font-family="DM Sans" font-size="38" font-weight="700" fill={CREAM}>{title}</text></g>
                <g opacity={fade}><rect x="42" y="1135" width="860" height="250" rx="36" fill="#09152a" fill-opacity="0.88" stroke={CREAM} stroke-opacity="0.45" stroke-width="2"/>{captions}</g>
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
