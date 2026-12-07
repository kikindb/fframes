//! A gentle Caeli Kids retelling of Noah's Ark with localized narration and karaoke captions.
use fframes::captions::{CaptionMode, CaptionRect, CaptionVerticalAlignment, Captions};
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir};
include_media_dir!(pub struct ArcaDeNoeMedia, "examples/arca-de-noe/media");
pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const DURATION: f32 = 62.0;
const OUTRO_START: f32 = 54.55;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
const SCENE_STARTS: [f32; 8] = [0.0, 8.11, 14.85, 20.58, 26.29, 34.02, 39.71, 46.95];
pub struct ArcaDeNoeVideo { captions: Captions }
impl Default for ArcaDeNoeVideo {
    fn default() -> Self {
        let captions = Captions::from_media("story-captions.json", CaptionRect::new(68.0, 1435.0, 944.0, 300.0))
            .font("DM Sans", 54).font_weight(500).line_height(1.14)
            .vertical_alignment(CaptionVerticalAlignment::Center).mode(CaptionMode::Karaoke)
            .active_fill(GOLD).upcoming_fill(CREAM).outline("#091326", 5.0);
        Self { captions }
    }
}
impl std::fmt::Debug for ArcaDeNoeVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("ArcaDeNoeVideo").finish_non_exhaustive() }
}
impl Video for ArcaDeNoeVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> { Duration::Seconds(DURATION) }
    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([
            AudioTrack::new("narration.wav", Second(0.0)..Eof).normalize_lufs(-14.0).fade_in(0.12).fade_out(0.8).voice(),
            AudioTrack::new("father-prayer.mp3", Second(0.0)..Eof).gain_db(-19.0).fade_in(1.2).fade_out(1.8),
        ])
    }
    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, DURATION - 0.001);
        let outro = t >= OUTRO_START;
        let scene = if outro { 7 } else { SCENE_STARTS.iter().rposition(|start| t >= *start).unwrap_or(0).min(7) };
        let scene_end = SCENE_STARTS.get(scene + 1).copied().unwrap_or(OUTRO_START).min(OUTRO_START);
        let local = ((t - SCENE_STARTS[scene]) / (scene_end - SCENE_STARTS[scene]).max(0.1)).clamp(0.0, 1.0);
        let image_name = format!("scene-{:02}.png", scene + 1);
        let art_fade = ((t - SCENE_STARTS[scene]) / 0.35).clamp(0.0, 1.0);
        let art = ctx.get_image(&image_name).map(|image| storybook_art(image, local, art_fade)).unwrap_or_else(Svgr::empty);
        let captions = self.captions.render(&mut frame, ctx);
        let fade = if t > DURATION - 0.8 { ((DURATION - t) / 0.8).clamp(0.0, 1.0) } else { 1.0 };
        let (eyebrow, heading) = if outro {
            ("CAELI KIDS", "MÁS HISTORIAS PARA TI")
        } else {
            match scene {
                0 => ("UNA HISTORIA BÍBLICA", "EL ARCA DE NOÉ"),
                1 => ("WORKING TOGETHER", "CONSTRUYEN EL ARCA"),
                2 => ("DE DOS EN DOS", "LLEGAN LOS ANIMALES"),
                3 => ("UN LUGAR SEGURO", "TODOS A BORDO"),
                4 => ("EN FAMILIA", "CUIDAN A LOS ANIMALES"),
                5 => ("DESPUÉS DE LA LLUVIA", "UNA PALOMA SALE"),
                6 => ("UNA SEÑAL DE ESPERANZA", "LA PALOMA REGRESA"),
                _ => ("UNA PROMESA DE DIOS", "EL ARCOÍRIS"),
            }
        };
        let card = if outro { end_card(t - OUTRO_START) } else { Svgr::empty() };
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs>
                    <linearGradient id="top-shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0.8" /><stop offset="0.72" stop-color="#091326" stop-opacity="0.28" /><stop offset="1" stop-color="#091326" stop-opacity="0" /></linearGradient>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0d1930" stop-opacity="0.05" /><stop offset="1" stop-color="#0d1930" stop-opacity="0.96" /></linearGradient>
                </defs>
                <rect width="1080" height="1920" fill="#13213a" />{art}<rect width="1080" height="400" fill="url(#top-shade)" />
                <text x="540" y="120" text-anchor="middle" font-family="DM Sans" font-size="22" font-weight="700" letter-spacing="4" fill={GOLD}>{eyebrow}</text>
                <text x="540" y="220" text-anchor="middle" font-family="DM Sans" font-size="49" font-weight="700" letter-spacing="1.5" fill={CREAM}>{heading}</text>{card}
                <g opacity={fade}>
                    <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                    <rect x="54" y="1395" width="972" height="385" rx="44" fill="#09152a" fill-opacity="0.60" stroke="#fff4df" stroke-opacity="0.22" stroke-width="2" />
                    <path d="M116 1426 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round" />{captions}
                    <text x="540" y="1850" text-anchor="middle" font-family="DM Sans" font-size="18" letter-spacing="3" fill={CREAM} opacity="0.68">"UNA HISTORIA PARA COMPARTIR"</text>
                </g>
            </svg>
        )
    }
}
fn storybook_art<'a>(image: &'a fframes::media::ImageData<'a>, local: f32, opacity: f32) -> Svgr<'a> {
    let href = image.href();
    let scale = 1.025 + local * 0.025;
    let drift_x = (local - 0.5) * 9.0;
    let drift_y = (local - 0.5) * -10.0;
    fframes::svgr!(<g opacity={opacity} transform={format!("translate(540 960) scale({scale}) translate({drift_x} {drift_y}) translate(-540 -960)")}><image href={href} x="0" y="0" width="1080" height="1920" preserveAspectRatio="xMidYMid slice" /></g>)
}
fn end_card(elapsed: f32) -> Svgr<'static> {
    let fade = (elapsed / 0.45).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - fade).powi(3);
    let up = (1.0 - ease) * 36.0;
    let like_progress = ((elapsed - 0.54) / 0.22).clamp(0.0, 1.0);
    let like_pulse = if elapsed > 0.34 && elapsed < 1.1 { 1.0 + 0.12 * ((elapsed - 0.34) * 7.0).sin().max(0.0) } else { 1.0 };
    let subscribe_progress = ((elapsed - 1.11) / 0.22).clamp(0.0, 1.0);
    let bell = if elapsed > 0.55 && elapsed < 1.6 { ((elapsed - 0.55) * 14.0).sin() * 5.0 } else { 0.0 };
    fframes::svgr!(
        <g transform={format!("translate(540 1030) scale({}) translate(-540 -1030) translate(0 {up})", 0.96 + 0.04 * ease)} opacity={fade} font-family="DM Sans" text-anchor="middle">
            <rect x="105" y="820" width="870" height="470" rx="48" fill="#09152a" fill-opacity="0.92" stroke="#fff4df" stroke-opacity="0.46" stroke-width="3" />
            <text x="540" y="920" font-size="30" font-weight="700" letter-spacing="3" fill={GOLD}>{"CAELI KIDS"}</text>
            <text x="540" y="990" font-size="25" fill={CREAM}>{"Comparte más historias con Caeli Kids"}</text>
            <g transform={format!("translate(0 0) scale({})", 0.86 + like_progress * 0.14 * like_pulse)} opacity={like_progress}><rect x="145" y="1040" width="355" height="132" rx="38" fill={GOLD} /><path d="M0 11 C0 1 13 -3 20 6 C27 -3 40 1 40 11 C40 22 20 34 20 34 C20 34 0 22 0 11 Z" transform="translate(195 1084) scale(1.25)" fill="#09152a" /><text x="365" y="1124" font-size="29" font-weight="700" fill="#09152a">{"ME GUSTA"}</text></g>
            <g transform={format!("translate(0 {}) rotate({bell} 760 1100)", (1.0 - subscribe_progress) * 18.0)} opacity={subscribe_progress}><rect x="580" y="1040" width="355" height="132" rx="38" fill={CREAM} /><path d="M20 2 C13 2 8 8 8 16 L8 25 L4 30 L36 30 L32 25 L32 16 C32 8 27 2 20 2 Z M16 36 C18 39 22 39 24 36" transform="translate(620 1082)" fill="none" stroke="#09152a" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" /><text x="790" y="1124" font-size="26" font-weight="700" fill="#09152a">{"SUSCRÍBETE"}</text></g>
        </g>
    )
}
