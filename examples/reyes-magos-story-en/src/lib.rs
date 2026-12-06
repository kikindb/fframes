//! A 60-second, vertical Nativity story narrated in English with timed karaoke captions.

use fframes::captions::{CaptionMode, CaptionRect, Captions};
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct ReyesMagosStoryEnMedia, "examples/reyes-magos-story-en/media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const CREAM: &str = "#fff4df";
const GOLD: &str = "#ffd37a";

pub struct ReyesMagosStoryEnVideo {
    captions: Captions,
}

impl Default for ReyesMagosStoryEnVideo {
    fn default() -> Self {
        let captions = Captions::from_media(
            "story-captions.json",
            CaptionRect::new(74.0, 1455.0, 932.0, 280.0),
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

impl std::fmt::Debug for ReyesMagosStoryEnVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReyesMagosStoryEnVideo")
            .finish_non_exhaustive()
    }
}

impl Video for ReyesMagosStoryEnVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(65.0)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([
            AudioTrack::new("narration.wav", Second(0.0)..Eof)
                .normalize_lufs(-16.0)
                .fade_in(0.12)
                .fade_out(0.8)
                .voice(),
            AudioTrack::new("winter-lights.mp3", Second(0.0)..Eof)
                .gain_db(-15.0)
                .fade_in(1.0)
                .fade_out(2.5),
        ])
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds().clamp(0.0, 64.999);
        let chapter_duration = 60.0 / 9.0;
        let chapter = if t >= 60.0 {
            9
        } else {
            (t / chapter_duration).floor() as usize
        };
        let local = if chapter == 9 {
            (t - 60.0) / 5.0
        } else {
            (t - chapter as f32 * chapter_duration) / chapter_duration
        };
        let captions = self.captions.render(&mut frame, ctx);
        let (eyebrow, title) = match chapter {
            0 => ("THE EAST · LONG AGO", "THREE TRAVELERS"),
            1 => ("A NEW LIGHT IN THE SKY", "THE STAR"),
            2 => ("THE STAR CALLS THEM", "THE JOURNEY BEGINS"),
            3 => ("JERUSALEM", "A QUESTION FOR HEROD"),
            4 => ("ON THE ROAD TO BETHLEHEM", "FOLLOWING THE STAR"),
            5 => ("A HUMBLE NIGHT", "JESUS IS BORN"),
            6 => ("BEFORE THE CHILD", "THREE GIFTS"),
            7 => ("WARNED IN A DREAM", "ANOTHER WAY HOME"),
            8 => ("A STORY OF HOPE", "LIGHT FOR THE WORLD"),
            _ => ("CAELI KIDS", "SUBSCRIBE"),
        };
        let (like_label, subscribe_label, card_label) = if chapter == 9 {
            ("LIKE", "SUBSCRIBE", "MORE STORIES FOR YOU")
        } else {
            ("", "", "")
        };
        let call_to_action = if chapter == 9 {
            fframes::svgr!(
                <g font-family="DM Sans" text-anchor="middle">
                    <rect x="100" y="650" width="880" height="520" rx="52" fill="#09152a" fill-opacity="0.88" stroke="#fff4df" stroke-opacity="0.4" stroke-width="3" />
                    <text x="540" y="755" font-size="34" font-weight="600" letter-spacing="2" fill={CREAM}>{card_label}</text>
                    <rect x="150" y="850" width="340" height="150" rx="42" fill={GOLD} />
                    <text x="320" y="943" font-size="32" font-weight="700" fill="#09152a">{like_label}</text>
                    <rect x="530" y="850" width="400" height="150" rx="42" fill="#d6534a" />
                    <text x="730" y="943" font-size="30" font-weight="700" fill={CREAM}>{subscribe_label}</text>
                </g>
            )
        } else {
            Svgr::empty()
        };
        let title_scale = 0.96 + (1.0 - (local - 0.5).abs() * 0.08).max(0.0) * 0.04;
        let title_y = 245.0 - (1.0 - local.min(0.35) / 0.35) * 24.0;
        let art_name = match chapter {
            0 => "scene-01-travelers.jpg",
            1 => "scene-02-star.jpg",
            2 => "scene-03-desert.jpg",
            3 => "scene-04-jerusalem.jpg",
            4 => "scene-05-bethlehem.jpg",
            5 => "scene-06-nativity.jpg",
            6 => "scene-07-gifts.jpg",
            7 => "scene-08-dream.jpg",
            _ => "scene-09-hope.jpg",
        };
        let illustration = ctx
            .get_image(art_name)
            .map(|image| storybook_art(image, local))
            .unwrap_or_else(Svgr::empty);
        let fade = if t > 64.1 {
            ((65.0 - t) / 0.9).clamp(0.0, 1.0)
        } else {
            1.0
        };

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1080 1920">
                <defs>
                    <linearGradient id="night" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#101b3a" />
                        <stop offset="0.55" stop-color="#244969" />
                        <stop offset="1" stop-color="#b7cbd0" />
                    </linearGradient>
                    <linearGradient id="top-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#091326" stop-opacity="0.82" />
                        <stop offset="0.72" stop-color="#091326" stop-opacity="0.34" />
                        <stop offset="1" stop-color="#091326" stop-opacity="0" />
                    </linearGradient>
                    <linearGradient id="caption-shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="#0d1930" stop-opacity="0.05" />
                        <stop offset="1" stop-color="#0d1930" stop-opacity="0.97" />
                    </linearGradient>
                </defs>

                <rect width="1080" height="1920" fill="url(#night)" />
                {illustration}
                <rect width="1080" height="390" fill="url(#top-shade)" />
                <text x="540" y="112" text-anchor="middle" font-family="DM Sans" font-size="22" font-weight="700" letter-spacing="5" fill={GOLD}>{eyebrow}</text>
                <text x="540" y={title_y} text-anchor="middle" font-family="DM Sans" font-size="58" font-weight="700" letter-spacing="1.4" fill={CREAM} transform={format!("translate(540 0) scale({title_scale} 1) translate(-540 0)")}>{title}</text>
                {call_to_action}

                <g opacity={fade}>
                    <rect x="0" y="1320" width="1080" height="600" fill="url(#caption-shade)" />
                    <rect x="54" y="1400" width="972" height="385" rx="44" fill="#09152a" fill-opacity="0.58" stroke="#fff4df" stroke-opacity="0.18" stroke-width="2" />
                    <path d="M116 1432 H964" stroke={GOLD} stroke-opacity="0.72" stroke-width="3" stroke-linecap="round" />
                    {captions}
                    <g font-family="DM Sans" fill={CREAM} opacity="0.62">
                        <circle cx="540" cy="1825" r="5" fill={GOLD} />
                        <text x="540" y="1870" text-anchor="middle" font-size="18" letter-spacing="4">"A CHRISTMAS STORY"</text>
                    </g>
                </g>
            </svg>
        )
    }
}

fn storybook_art<'a>(image: &'a fframes::media::ImageData<'a>, local: f32) -> Svgr<'a> {
    let href = image.href();
    let scale = 1.015 + local * 0.025;
    let drift = (local - 0.5) * 14.0;
    fframes::svgr!(
        <g transform={format!("translate({drift} -12) translate(540 810) scale({scale}) translate(-540 -810)")}>
            <image href={href} x="0" y="0" width="1080" height="1620" preserveAspectRatio="xMidYMid slice" />
        </g>
    )
}
