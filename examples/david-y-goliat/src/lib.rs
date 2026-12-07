use fframes::captions::{CaptionMode, CaptionRect, CaptionVerticalAlignment, Captions};
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video, include_media_dir};
include_media_dir!(pub struct StoryMedia, "examples/david-y-goliat/media");
pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
include!("generated_timing.rs");
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";
pub struct DavidStory { captions: Captions, tiktok_mode: bool }
impl Default for DavidStory {
 fn default() -> Self { Self { captions: Captions::from_media("story-captions.json", CaptionRect::new(70.0, 1400.0, 940.0, 360.0)).font("DM Sans", 56).font_weight(500).mode(CaptionMode::Karaoke).active_fill(GOLD).upcoming_fill(CREAM).outline("#091326", 5.0).vertical_alignment(CaptionVerticalAlignment::Center), tiktok_mode: false } }
}
impl DavidStory { pub fn tiktok() -> Self { Self { captions: Captions::from_media("story-captions.json", CaptionRect::new(60.0, 1142.0, 820.0, 240.0)).font("DM Sans", 44).font_weight(500).mode(CaptionMode::Karaoke).active_fill(GOLD).upcoming_fill(CREAM).outline("#091326", 5.0).vertical_alignment(CaptionVerticalAlignment::Center), tiktok_mode: true } } }
impl std::fmt::Debug for DavidStory { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("DavidStory").finish_non_exhaustive() } }
impl Video for DavidStory {
 const FPS: usize = 30; const WIDTH: usize = WIDTH; const HEIGHT: usize = HEIGHT; const BACKGROUND_COLOR: Color = Color::BLACK;
 fn duration(&self) -> Duration<'_> { Duration::Seconds(DURATION) }
 fn audio(&self) -> AudioMap<'_> { AudioMap::from([
  AudioTrack::new("narration.wav", Second(0.0)..Eof).normalize_lufs(-18.0).fade_in(0.12).fade_out(0.8).voice(),
  AudioTrack::new(if self.tiktok_mode { "tiktok-music.mp3" } else { "music-bed.mp3" }, Second(0.0)..Eof).gain_db(-19.0).fade_in(1.5).fade_out(2.5),
 ]) }
 fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
  let t = frame.seconds().clamp(0.0, DURATION - 0.001);
  let outro = t >= SCENE_STARTS[9];
  let scene = SCENE_STARTS[..9].partition_point(|start| *start <= t).saturating_sub(1).min(8);
  let next = if scene < 8 { SCENE_STARTS[scene + 1] } else { SCENE_STARTS[9] };
  let local = ((t - SCENE_STARTS[scene]) / (next - SCENE_STARTS[scene]).max(0.1)).clamp(0.0, 1.0);
  let names = ["scene-01-camp.png", "scene-02-provisions.png", "scene-03-challenge.png", "scene-04-offer.png", "scene-05-armor.png", "scene-06-stones.png", "scene-07-approach.png", "scene-08-sling.png", "scene-09-victory.png"];
  let hook_phase = self.tiktok_mode && t < 2.8;
  let eyebrow = if hook_phase { "" } else if outro { "CAELI KIDS" } else { "UNA HISTORIA DE VALOR" };
  let title = if hook_phase { "" } else if outro { "¡SUSCRÍBETE!" } else { TITLES[scene] };
  let hook = if hook_phase { fframes::svgr!(<g font-family="DM Sans" text-anchor="middle"><rect x="430" y="350" width="610" height="270" rx="40" fill="#09152a" fill-opacity="0.94" stroke="#ffd37a" stroke-opacity="0.75" stroke-width="3"/><text x="735" y="420" font-size="20" font-weight="700" letter-spacing="3" fill={GOLD}>{"CAELI KIDS"}</text><text x="735" y="490" font-size="39" font-weight="700" fill={CREAM}>{"¿CÓMO VENCIÓ DAVID"}</text><text x="735" y="545" font-size="39" font-weight="700" fill={GOLD}>{"A GOLIAT?"}</text></g>) } else { Svgr::empty() };
  let image = ctx.get_image(names[scene]);
  let story_fade = if outro { (1.0 - (t - SCENE_STARTS[9]) / 0.6).clamp(0.0, 1.0) } else { 1.0 };
  let art = image.map(|image| { let href = image.href(); let scale = 1.015 + local * 0.025; let drift = (local - 0.5) * 12.0; let fade_in = ((t - SCENE_STARTS[scene]) / 0.35).clamp(0.0, 1.0) * story_fade;
    fframes::svgr!(<g opacity={fade_in} transform={format!("translate({drift} -8) translate(540 820) scale({scale}) translate(-540 -820)")}><image href={href} x="0" y="0" width="1080" height="1640" preserveAspectRatio="xMidYMid slice" /></g>) }).unwrap_or_else(Svgr::empty);
  let captions = self.captions.render(&mut frame, ctx);
  let like_progress = ((t - LIKE_START) / 0.42).clamp(0.0, 1.0);
  let like_ease = 1.0 - (1.0 - like_progress).powi(3);
  let subscribe_progress = ((t - SUBSCRIBE_START) / 0.48).clamp(0.0, 1.0);
  let subscribe_ease = 1.0 - (1.0 - subscribe_progress).powi(3);
  let card = if outro { fframes::svgr!(<g font-family="DM Sans" text-anchor="middle"><rect x="120" y="620" width="840" height="500" rx="52" fill="#09152a" fill-opacity="0.91" stroke="#fff4df" stroke-opacity="0.48" stroke-width="3"/><text x="540" y="745" font-size="38" font-weight="700" letter-spacing="2" fill={CREAM}>{"MÁS HISTORIAS PARA TI"}</text><g opacity={like_progress} transform={format!("translate(335 915) scale({}) translate(-335 -915) translate(0 {})", 0.86 + 0.14 * like_ease, (1.0 - like_ease) * 28.0)}><rect x="165" y="840" width="340" height="150" rx="42" fill={GOLD}/><text x="335" y="932" font-size="31" font-weight="700" fill="#09152a">{LIKE_LABEL}</text></g><g opacity={subscribe_progress} transform={format!("translate(727 915) scale({}) translate(-727 -915) translate(0 {})", 0.84 + 0.16 * subscribe_ease, (1.0 - subscribe_ease) * 30.0)}><rect x="540" y="840" width="375" height="150" rx="42" fill="#d6534a"/><text x="727" y="932" font-size="29" font-weight="700" fill={CREAM}>{SUBSCRIBE_LABEL}</text></g></g>) } else { Svgr::empty() };
  let fade = ((DURATION - t) / 0.9).clamp(0.0, 1.0);
  let eyebrow_y = if self.tiktok_mode { 420 } else { 112 };
  let title_y = if self.tiktok_mode { 505 } else { 220 };
  let caption_panel = if self.tiktok_mode { fframes::svgr!(<g opacity={fade}><rect x="42" y="1140" width="860" height="250" rx="38" fill="#09152a" fill-opacity="0.76" stroke="#fff4df" stroke-opacity="0.24" stroke-width="2"/><path d="M92 1168 H852" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round"/>{captions}</g>) } else { fframes::svgr!(<g opacity={fade}><rect x="54" y="1380" width="972" height="400" rx="44" fill="#09152a" fill-opacity="0.74" stroke="#fff4df" stroke-opacity="0.24" stroke-width="2"/><path d="M116 1412 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round"/>{captions}</g>) };
  fframes::svgr!(<svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920"><defs><linearGradient id="shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#091326" stop-opacity="0.7"/><stop offset="1" stop-color="#091326" stop-opacity="0"/></linearGradient></defs><rect width="1080" height="1920" fill="#101b3a"/>{art}<rect width="1080" height="390" fill="url(#shade)"/><text x="540" y={eyebrow_y} text-anchor="middle" font-family="DM Sans" font-size="22" font-weight="700" letter-spacing="5" fill={GOLD}>{eyebrow}</text><text x="540" y={title_y} text-anchor="middle" font-family="DM Sans" font-size="58" font-weight="700" fill={CREAM}>{title}</text>{hook}{card}{caption_panel}</svg>)
 }
}
const TITLES: [&str; 9] = ["EL VALLE DE ELA", "EL DESAFÍO DEL GIGANTE", "DAVID LLEGA AL CAMPAMENTO", "DAVID SE OFRECE", "UNA ARMADURA PESADA", "CINCO PIEDRAS LISAS", "DAVID AVANZA", "LA HONDA Y LA PIEDRA", "EL PUEBLO RECUPERA EL VALOR"];
const LIKE_LABEL: &str = "DALE LIKE";
const SUBSCRIBE_LABEL: &str = "SUSCRÍBETE";
