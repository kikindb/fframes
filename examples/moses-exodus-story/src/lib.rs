//! Bilingual, illustrated retelling of Exodus 1–14 for Caeli Kids.

use fframes::captions::{CaptionMode, CaptionRect, CaptionVerticalAlignment, Captions};
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir};

include_media_dir!(pub struct MosesExodusMedia, "examples/moses-exodus-story/media");
mod es_timing { include!("generated_timing_es.rs"); }
mod en_timing { include!("generated_timing_en.rs"); }

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const TRANSITION: f32 = 0.55;
const SCENES: [&str; 26] = [
    "scene-01-slavery.png", "scene-02-decree.png", "scene-03-hidden.png",
    "scene-04-basket.png", "scene-05-discovery.png", "scene-06-reunion.png",
    "scene-07-palace.png", "scene-08-flight.png", "scene-09-midian.png",
    "scene-10-bush.png", "scene-11-aaron.png", "scene-12-pharaoh.png",
    "scene-13-nile.png", "scene-14-frogs.png", "scene-15-insects.png",
    "scene-16-livestock.png", "scene-17-hail.png", "scene-18-locusts.png",
    "scene-19-darkness.png", "scene-20-passover.png", "scene-21-departure.png",
    "scene-22-pillar.png", "scene-23-sea.png", "scene-24-parting.png",
    "scene-25-crossing.png", "scene-26-shore.png",
];

#[derive(Clone, Copy)]
pub enum Language { Spanish, English }

pub struct MosesExodusStory {
    language: Language,
    captions: Captions,
    scene_starts: [f32; 27],
    duration: f32,
    like_start: f32,
    subscribe_start: f32,
}

impl MosesExodusStory {
    #[must_use]
    pub fn new(language: Language) -> Self {
        let caption_file = match language { Language::Spanish => "captions-es.json", Language::English => "captions-en.json" };
        let captions = Captions::from_media(caption_file, CaptionRect::new(170.0, 770.0, 1580.0, 220.0))
            .font("DM Sans", 40).font_weight(500).mode(CaptionMode::Karaoke)
            .active_fill(GOLD).upcoming_fill(CREAM).outline("#091326", 4.0)
            .vertical_alignment(CaptionVerticalAlignment::Center);
        let (scene_starts, duration, like_start, subscribe_start) = match language {
            Language::Spanish => (es_timing::SCENE_STARTS, es_timing::DURATION, es_timing::LIKE_START, es_timing::SUBSCRIBE_START),
            Language::English => (en_timing::SCENE_STARTS, en_timing::DURATION, en_timing::LIKE_START, en_timing::SUBSCRIBE_START),
        };
        Self { language, captions, scene_starts, duration, like_start, subscribe_start }
    }
}

impl std::fmt::Debug for MosesExodusStory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("MosesExodusStory").finish_non_exhaustive() }
}

impl Video for MosesExodusStory {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> { Duration::Seconds(self.duration) }

    fn audio(&self) -> AudioMap<'_> {
        let narration = match self.language { Language::Spanish => "narration-es.wav", Language::English => "narration-en.wav" };
        let music = match self.language { Language::Spanish => "music-es.mp3", Language::English => "music-en.mp3" };
        AudioMap::from([
            AudioTrack::new(narration, Second(0.0)..Eof).normalize_lufs(-18.0).fade_in(0.2).fade_out(1.0).voice(),
            AudioTrack::new(music, Second(0.0)..Eof).gain_db(-21.0).fade_in(2.0),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, self.duration - 0.001);
        let outro_start = self.scene_starts[26];
        let outro = t >= outro_start;
        let scene = self.scene_starts[..26].partition_point(|start| *start <= t).saturating_sub(1).min(25);
        let next = self.scene_starts[scene + 1];
        let local = ((t - self.scene_starts[scene]) / (next - self.scene_starts[scene]).max(0.1)).clamp(0.0, 1.0);
        let art_opacity = if scene == 0 { (t / TRANSITION).clamp(0.0, 1.0) } else { ((t - self.scene_starts[scene]) / TRANSITION).clamp(0.0, 1.0) };
        let scale = 1.008 + local * 0.024;
        let drift_x = (local - 0.5) * 18.0;
        let drift_y = ((local * std::f32::consts::PI).sin() - 0.5) * 8.0;
        let previous_art = if scene > 0 && t < self.scene_starts[scene] + TRANSITION {
            image_layer(ctx, SCENES[scene - 1], 1.0 - art_opacity, 1.0 + local * 0.015, -drift_x, drift_y * 0.5)
        } else { Svgr::empty() };
        let current_art = image_layer(ctx, SCENES[scene], art_opacity, scale, drift_x, drift_y);
        let art_layers = vec![previous_art, current_art];
        let captions = self.captions.render(&mut frame, ctx);
        let titles = match self.language {
            Language::Spanish => ["ISRAEL EN EGIPTO", "UNA ORDEN CRUEL", "MIRIAM AYUDA", "LA CANASTA", "HALLADO EN EL NILO", "UNA FAMILIA UNIDA", "MOISÉS CRECE", "CAMINO A MADIÁN", "UNA NUEVA VIDA", "LA ZARZA ARDIENTE", "DIOS LLAMA A MOISÉS", "ANTE EL FARAÓN", "EL NILO CAMBIA", "RANAS POR TODAS PARTES", "MOSQUITOS Y MOSCAS", "GANADO Y LLAGAS", "GRANIZO EN EGIPTO", "LANGOSTAS EN EGIPTO", "OSCURIDAD EN EGIPTO", "LA NOCHE DE PASCUA", "LA SALIDA DE EGIPTO", "GUIADOS POR DIOS", "FRENTE AL MAR", "UN CAMINO ENTRE LAS AGUAS", "EL PUEBLO CRUZA", "LIBRES AL OTRO LADO"],
            Language::English => ["ISRAEL IN EGYPT", "A CRUEL ORDER", "MIRIAM HELPS", "THE BASKET", "FOUND ON THE NILE", "A FAMILY REUNITED", "MOSES GROWS UP", "THE ROAD TO MIDIAN", "A NEW LIFE", "THE BURNING BUSH", "GOD CALLS MOSES", "BEFORE PHARAOH", "THE NILE CHANGES", "FROGS EVERYWHERE", "GNATS AND FLIES", "LIVESTOCK AND SORES", "HAIL IN EGYPT", "LOCUSTS IN EGYPT", "DARKNESS IN EGYPT", "PASSOVER NIGHT", "LEAVING EGYPT", "GUIDED BY GOD", "AT THE SEA", "A PATH THROUGH THE WATER", "THE PEOPLE CROSS", "FREE ON THE FAR SHORE"],
        };
        let (headline, more, like, subscribe) = match self.language {
            Language::Spanish => ("UNA HISTORIA DE ÉXODO 1–14", "MÁS HISTORIAS DE LA BIBLIA", "DALE ME GUSTA", "SUSCRÍBETE"),
            Language::English => ("A STORY FROM EXODUS 1–14", "MORE BIBLE STORIES", "LIKE", "SUBSCRIBE"),
        };
        let title = if outro { "CAELI KIDS" } else { titles[scene] };
        let eyebrow = if outro { more } else { headline };
        let like_progress = ((t - self.like_start) / 0.42).clamp(0.0, 1.0);
        let subscribe_progress = ((t - self.subscribe_start) / 0.42).clamp(0.0, 1.0);
        let card_progress = ((t - outro_start) / 0.6).clamp(0.0, 1.0);
        let card = if outro { fframes::svgr!(
            <g opacity={card_progress} font-family="DM Sans" text-anchor="middle">
                <rect x="300" y="220" width="1320" height="500" rx="48" fill="#09152a" fill-opacity="0.96" stroke={CREAM} stroke-opacity="0.62" stroke-width="3"/>
                <text x="960" y="335" font-size="34" font-weight="700" letter-spacing="3" fill={GOLD}>{eyebrow}</text>
                <text x="960" y="430" font-size="58" font-weight="700" fill={CREAM}>{title}</text>
                <g opacity={like_progress} transform={format!("translate(500 505) scale({})", 0.9 + like_progress * 0.1)}><rect width="410" height="122" rx="34" fill={GOLD}/><text x="205" y="78" font-size="34" font-weight="700" fill="#09152a">{like}</text></g>
                <g opacity={subscribe_progress} transform={format!("translate(1010 505) scale({})", 0.9 + subscribe_progress * 0.1)}><rect width="410" height="122" rx="34" fill={CREAM}/><text x="205" y="78" font-size="32" font-weight="700" fill="#09152a">{subscribe}</text></g>
            </g>
        ) } else { Svgr::empty() };
        let fade = ((self.duration - t) / 1.0).clamp(0.0, 1.0);
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                <defs><linearGradient id="shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0.72"/><stop offset="1" stop-color="#091326" stop-opacity="0"/></linearGradient><linearGradient id="foot" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0"/><stop offset="1" stop-color="#091326" stop-opacity="0.88"/></linearGradient></defs>
                <rect width="1920" height="1080" fill="#101b3a"/>{art_layers}
                {if outro { fframes::svgr!(<rect width="1920" height="1080" fill="#101b3a" opacity={card_progress}/>) } else { Svgr::empty() }}
                <rect width="1920" height="190" fill="url(#shade)"/>
                <text x="960" y="66" text-anchor="middle" font-family="DM Sans" font-size="23" font-weight="700" letter-spacing="4" fill={GOLD}>{eyebrow}</text>
                <text x="960" y="132" text-anchor="middle" font-family="DM Sans" font-size="44" font-weight="700" fill={CREAM}>{title}</text>
                <g opacity={fade}><rect x="0" y="700" width="1920" height="380" fill="url(#foot)"/><rect x="160" y="760" width="1600" height="240" rx="38" fill="#09152a" fill-opacity="0.78" stroke={CREAM} stroke-opacity="0.3" stroke-width="2"/><path d="M220 786 H1700" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round"/>{captions}<text x="960" y="1042" text-anchor="middle" font-family="DM Sans" font-size="18" letter-spacing="4" fill={CREAM} opacity="0.72">{"CAELI KIDS"}</text></g>
                {card}
            </svg>
        )
    }
}

fn image_layer<'a>(ctx: &FFramesContext<'a, '_>, name: &str, opacity: f32, scale: f32, drift_x: f32, drift_y: f32) -> Svgr<'a> {
    if opacity <= 0.0 { return Svgr::empty(); }
    let Some(image) = ctx.get_image(name) else { return Svgr::empty(); };
    let href = image.href();
    fframes::svgr!(<g opacity={opacity} transform={format!("translate({drift_x} {drift_y}) translate(960 540) scale({scale}) translate(-960 -540)")}><image href={href} x="0" y="0" width="1920" height="1080" preserveAspectRatio="xMidYMid slice"/></g>)
}

#[cfg(all(not(test), feature = "dynamic-linking", any(target_os = "macos", target_os = "linux"), not(target_feature = "crt-static")))]
use fframes_dylib as _;
