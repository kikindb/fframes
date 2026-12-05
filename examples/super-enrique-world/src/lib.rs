//! A 30-second promotional video for Super Enrique World.

use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr, Video,
    include_media_dir,
};

include_media_dir!(pub struct SuperEnriqueWorldMedia, "examples/super-enrique-world/media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;

const FONT: &str = "DM Sans";
const CREAM: &str = "#fff4d7";
const GOLD: &str = "#f5bd58";
const INK: &str = "#102333";

const WORLDS: [&str; 9] = [
    "TALLER",
    "CRISTAL",
    "CANDY",
    "COSTA",
    "SELVA",
    "NIEVE",
    "CALDERA",
    "ESTRELLAS",
    "HOTEL",
];

const PALETTES: [[&str; 5]; 9] = [
    ["#132c3d", "#1d5165", "#317c7e", "#d69b54", "#f4d59b"],
    ["#0c2d45", "#176a8a", "#50a7a3", "#7ee0c3", "#e9f0d4"],
    ["#29163e", "#68417d", "#b65d9b", "#f2bd61", "#fff0ba"],
    ["#0c4964", "#167b91", "#28a6a3", "#eab957", "#ffedc4"],
    ["#15372f", "#225d4e", "#39845b", "#88b75b", "#d9e5a4"],
    ["#152f4b", "#315d86", "#7199b6", "#b9d9e5", "#effaff"],
    ["#2b1a32", "#613344", "#a64f43", "#df813d", "#ffd18b"],
    ["#090e2b", "#161f59", "#293a81", "#665da6", "#d5c8ff"],
    ["#171722", "#2c2c43", "#55536a", "#a58c68", "#f1dfb7"],
];

pub struct SuperEnriqueWorldVideo<'a> {
    pub media: &'a SuperEnriqueWorldMedia,
    title: String,
    title_upper: String,
}

impl<'a> SuperEnriqueWorldVideo<'a> {
    pub fn new(media: &'a SuperEnriqueWorldMedia, title: &str) -> Self {
        Self {
            media,
            title: title.to_owned(),
            title_upper: title.to_uppercase(),
        }
    }
}

impl std::fmt::Debug for SuperEnriqueWorldVideo<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SuperEnriqueWorldVideo")
            .field("title", &self.title)
            .finish()
    }
}

impl Video for SuperEnriqueWorldVideo<'_> {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(30.0)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([AudioTrack::new("night-signal.wav", Second(0.0)..Eof)
            .normalize_lufs(-16.0)
            .fade_in(0.35)
            .fade_out(1.6)])
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let time = frame.seconds().clamp(0.0, 29.999);
        let chapter = ((time / 5.0).floor() as usize).min(5);
        let local = time - chapter as f32 * 5.0;
        let world = match chapter {
            1 => ((local * 1.8).floor() as usize).min(8),
            2 => 3,
            3 => 4,
            4 => 7,
            5 => 8,
            _ => 0,
        };
        let colors = PALETTES[world];

        let (eyebrow, headline, subline) = match chapter {
            0 => (
                "UNA SEÑAL PERDIDA",
                "LA NOCHE\nNECESITA UN HÉROE",
                "Enrique conoce cada cable. Ahora le toca salvar la ruta.",
            ),
            1 => (
                "UN MUNDO NUEVO EN CADA PARADA",
                "NUEVE MUNDOS.\nUNA GRAN AVENTURA.",
                "Del taller a las estrellas: cada ruta tiene su propio ritmo.",
            ),
            2 => (
                "PLATAFORMAS CON PERSONALIDAD",
                "CORRE. SALTA.\nDISPARA. AVANZA.",
                "Domina cada salto, esquiva peligros y activa tu pulso.",
            ),
            3 => (
                "NO HAY DOS RUTAS IGUALES",
                "45 RUTAS\nPARA EXPLORAR.",
                "Atajos, secretos, relevos y una señal que vuelve a brillar.",
            ),
            4 => (
                "CADA MUNDO GUARDA UN RETO",
                "GUARDIANES\nDE OTRO NIVEL.",
                "Lee sus patrones. Encuentra el momento. Llega hasta el final.",
            ),
            _ => (
                "LA AVENTURA YA TE ESTÁ LLAMANDO",
                "SUPER ENRIQUE\nWORLD",
                "Restaurá la señal. Jugalo en tu navegador.",
            ),
        };
        let headline_first = if chapter == 5 {
            self.title_upper.as_str()
        } else {
            headline.lines().next().unwrap_or("")
        };
        let headline_second = if chapter == 5 {
            ""
        } else {
            headline.lines().nth(1).unwrap_or("")
        };

        let mut character_x = match chapter {
            0 => 1220.0 + local * 36.0,
            1 => 1230.0,
            2 => 280.0 + local * 230.0,
            3 => 350.0 + local * 115.0,
            4 => 1170.0 + local * 22.0,
            _ => 1190.0,
        };
        character_x += (time * 2.1).sin() * 12.0;

        let jumping = chapter == 2 && (1.0..3.4).contains(&local);
        let jump_phase = ((local - 1.0) / 2.4).clamp(0.0, 1.0);
        let character_y = 405.0
            - if jumping {
                (jump_phase * std::f32::consts::PI).sin() * 360.0
            } else {
                0.0
            };
        let character_size = 500.0;

        let (sprite_x, sprite_y) = if chapter == 5 && local > 2.7 {
            let victory = ((local * 8.0).floor() as usize).min(3);
            [(1024, 768), (0, 1024), (256, 1024), (512, 1024)][victory]
        } else if jumping {
            if jump_phase < 0.36 {
                if jump_phase < 0.18 {
                    (512, 512)
                } else {
                    (768, 512)
                }
            } else if jump_phase < 0.70 {
                (1024, 512)
            } else if jump_phase < 0.86 {
                (0, 768)
            } else {
                (256, 768)
            }
        } else if chapter == 0 || chapter == 5 {
            let idle = ((time * 5.0).floor() as usize) % 4;
            [(0, 0), (256, 0), (512, 0), (768, 0)][idle]
        } else {
            let run = ((time * 12.0).floor() as usize) % 8;
            [
                (1024, 0),
                (0, 256),
                (256, 256),
                (512, 256),
                (768, 256),
                (1024, 256),
                (0, 512),
                (256, 512),
            ][run]
        };

        let character = ctx.get_image("atlas_game.png").map(|atlas| {
            fframes::svgr!(
                <svg xmlns="http://www.w3.org/2000/svg"
                     x={character_x} y={character_y} width={character_size} height={character_size}
                     viewBox={format!("{sprite_x} {sprite_y} 256 256")}
                     preserveAspectRatio="xMidYMid meet" overflow="hidden">
                    <image href={atlas.href()} x="0" y="0" width="1280" height="1280" />
                </svg>
            )
        });

        let stars = (0..42)
            .map(|index| {
                let i = index as f32;
                let x = (i * 173.0 + time * (18.0 + i % 19.0)) % WIDTH as f32;
                let y = 55.0 + (i * 97.0) % 520.0;
                let radius = 1.5 + (i % 4.0) * 0.8;
                let opacity = 0.25 + ((i + time * 2.0).sin() + 1.0) * 0.28;
                fframes::svgr!(<circle cx={x} cy={y} r={radius} fill={CREAM} opacity={opacity} />)
            })
            .collect::<Vec<_>>();

        let world_cards = WORLDS
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let column = index % 3;
                let row = index / 3;
                let x = 135.0 + column as f32 * 290.0;
                let y = 575.0 + row as f32 * 94.0;
                let highlighted = chapter == 1 && index == world;
                let fill = if highlighted { GOLD } else { "#ffffff" };
                let text_fill = if highlighted { INK } else { CREAM };
                let opacity = if chapter == 1 { 1.0 } else { 0.0 };
                fframes::svgr!(
                    <g opacity={opacity}>
                        <rect x={x} y={y} width="260" height="66" rx="19"
                              fill={fill} fill-opacity={if highlighted { "1" } else { "0.10" }}
                              stroke={if highlighted { GOLD } else { CREAM }} stroke-opacity="0.38" />
                        <text x={x + 24.0} y={y + 43.0} font-family={FONT} font-size="25"
                              font-weight="700" letter-spacing="1.2" fill={text_fill}>
                            {format!("{:02}  {name}", index + 1)}
                        </text>
                    </g>
                )
            })
            .collect::<Vec<_>>();

        let route_nodes = (0..11)
            .map(|index| {
                let x = 160.0 + index as f32 * 142.0;
                let wave = ((index as f32 * 0.8 + local * 2.0).sin()) * 54.0;
                let y = 770.0 + wave;
                let fill = if index % 3 == 0 { GOLD } else { CREAM };
                fframes::svgr!(
                    <g>
                        <circle cx={x} cy={y} r="26" fill={fill} fill-opacity="0.15" />
                        <circle cx={x} cy={y} r="8" fill={fill} />
                    </g>
                )
            })
            .collect::<Vec<_>>();

        let jump_arc = if jumping {
            let orb_x = character_x + 425.0;
            let orb_y = character_y + 220.0;
            Some(fframes::svgr!(
                <g>
                    <circle cx={orb_x} cy={orb_y} r="94" fill={GOLD} fill-opacity="0.10" />
                    <circle cx={orb_x} cy={orb_y} r="48" fill="none" stroke={GOLD} stroke-width="5" stroke-opacity="0.8" />
                    <circle cx={orb_x} cy={orb_y} r="14" fill={CREAM} />
                    <path d={format!("M {} {} Q {} {} {} {}", orb_x - 230.0, orb_y + 135.0, orb_x - 110.0, orb_y - 110.0, orb_x - 22.0, orb_y - 36.0)}
                          fill="none" stroke={CREAM} stroke-width="7" stroke-linecap="round" stroke-opacity="0.46" />
                </g>
            ))
        } else {
            None
        };

        let guardian = if chapter == 4 {
            Some(fframes::svgr!(
                <g transform="translate(1410 420)">
                    <ellipse cx="160" cy="290" rx="185" ry="210" fill="#070d24" fill-opacity="0.62" />
                    <path d="M25 185 Q-70 90 -26 5 Q70 69 90 143 M295 185 Q390 90 346 5 Q250 69 230 143"
                          fill="#131b39" stroke={GOLD} stroke-width="12" stroke-linejoin="round" />
                    <path d="M20 264 Q16 112 160 102 Q304 112 300 264 L264 428 Q160 484 56 428 Z"
                          fill="#242b50" stroke="#8790c4" stroke-width="8" />
                    <path d="M63 239 Q101 196 137 235 Q105 269 63 239 M183 235 Q219 196 257 239 Q215 269 183 235"
                          fill={GOLD} />
                    <path d="M98 338 Q160 370 222 338" fill="none" stroke={CREAM} stroke-width="11" stroke-linecap="round" />
                    <circle cx="160" cy="297" r="24" fill="#ff805e" fill-opacity="0.85" />
                </g>
            ))
        } else {
            None
        };

        let panel_opacity = if chapter == 5 { 0.34 } else { 0.17 };
        let fade = if time > 29.45 {
            (29.999 - time) / 0.55
        } else {
            1.0
        };

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 1080" width={WIDTH} height={HEIGHT}>
                <defs>
                    <linearGradient id="sky" x1="0" y1="0" x2="0.86" y2="1">
                        <stop offset="0" stop-color={colors[0]} />
                        <stop offset="0.62" stop-color={colors[1]} />
                        <stop offset="1" stop-color={colors[2]} />
                    </linearGradient>
                    <linearGradient id="land" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color={colors[3]} />
                        <stop offset="1" stop-color={colors[0]} />
                    </linearGradient>
                    <radialGradient id="signal" cx="0.5" cy="0.5" r="0.5">
                        <stop offset="0" stop-color={colors[4]} stop-opacity="0.92" />
                        <stop offset="0.32" stop-color={colors[4]} stop-opacity="0.24" />
                        <stop offset="1" stop-color={colors[4]} stop-opacity="0" />
                    </radialGradient>
                </defs>

                <rect width={WIDTH} height={HEIGHT} fill="url(#sky)" />
                <circle cx={1520.0 - time * 17.0} cy="250" r="470" fill="url(#signal)" />
                {stars}

                <path d="M0 645 Q180 520 350 636 T700 620 T1050 646 T1400 590 T1920 636 L1920 910 L0 910 Z"
                      fill={colors[0]} fill-opacity="0.56" />
                <path d="M0 742 Q220 652 430 738 T850 720 T1260 748 T1650 684 T1920 736 L1920 942 L0 942 Z"
                      fill={colors[1]} fill-opacity="0.56" />

                <g opacity="0.2" stroke={CREAM} stroke-width="2">
                    <path d="M0 605 H1920" />
                    <path d="M0 690 H1920" />
                    <path d="M0 775 H1920" />
                </g>

                <g opacity="0.45" fill={colors[4]}>
                    <circle cx="1470" cy="205" r="68" />
                    <circle cx="1560" cy="235" r="43" />
                    <circle cx="1375" cy="244" r="31" />
                </g>

                <path d="M0 828 H1920 V1080 H0 Z" fill="url(#land)" />
                <path d="M0 826 Q235 802 480 828 T960 821 T1440 827 T1920 813"
                      fill="none" stroke={colors[4]} stroke-width="12" stroke-opacity="0.92" />
                <path d="M0 892 H1920 M0 950 H1920 M0 1008 H1920"
                      fill="none" stroke={CREAM} stroke-opacity="0.12" stroke-width="3" />

                <g transform={format!("translate({}, {})", 1530.0 + (time * 0.8).sin() * 24.0, 420.0)}>
                    <path d="M-17 405 V0 Q0 -34 17 0 V405" fill={colors[0]} stroke={CREAM} stroke-opacity="0.45" stroke-width="4" />
                    <rect x="-44" y="-24" width="88" height="28" rx="12" fill={colors[4]} />
                    <circle cx="0" cy="-10" r="260" fill="none" stroke={colors[4]} stroke-opacity="0.2" stroke-width="4" />
                    <circle cx="0" cy="-10" r="193" fill="none" stroke={colors[4]} stroke-opacity="0.28" stroke-width="4" />
                    <circle cx="0" cy="-10" r="120" fill="url(#signal)" />
                </g>

                <rect x="84" y="104" width="1050" height="458" rx="42"
                      fill="#081728" fill-opacity={panel_opacity}
                      stroke={CREAM} stroke-opacity="0.12" stroke-width="2" />

                <text x="136" y="173" font-family={FONT} font-size="24" font-weight="700"
                      letter-spacing="5" fill={colors[4]}>{eyebrow}</text>
                <text x="132" y="278" font-family={FONT} font-size={if chapter == 5 { "68" } else { "73" }}
                      font-weight="700" letter-spacing="-1.5" fill="#071522" opacity="0.4">
                    {headline_first}
                </text>
                <text x="128" y="272" font-family={FONT} font-size={if chapter == 5 { "68" } else { "73" }}
                      font-weight="700" letter-spacing="-1.5" fill={CREAM}>
                    {headline_first}
                </text>
                <text x="128" y="358" font-family={FONT} font-size={if chapter == 5 { "84" } else { "73" }}
                      font-weight="700" letter-spacing="-1.5" fill={CREAM}>
                    {headline_second}
                </text>
                <text x="136" y="431" font-family={FONT} font-size="29" font-weight="500"
                      fill={CREAM} fill-opacity="0.86">{subline}</text>

                <g opacity={if chapter == 1 { "1" } else { "0" }}>
                    {world_cards}
                </g>

                <g opacity={if chapter == 3 { "1" } else { "0" }}>
                    <path d="M150 770 Q430 590 720 780 T1300 750 T1790 730"
                          fill="none" stroke={CREAM} stroke-opacity="0.35" stroke-width="5" stroke-dasharray="12 18" />
                    {route_nodes}
                    <text x="138" y="1012" font-family={FONT} font-size="25" font-weight="700"
                          letter-spacing="4" fill={CREAM} fill-opacity="0.72">"CHECKPOINT / ATAJO / RELÉ"</text>
                </g>

                {guardian}
                {jump_arc}
                {character}

                <g opacity={if chapter == 5 { "1" } else { "0" }}>
                    <rect x="135" y="820" width="492" height="74" rx="24" fill={GOLD} />
                    <text x="381" y="868" text-anchor="middle" font-family={FONT} font-size="26"
                          font-weight="700" letter-spacing="2" fill={INK}>"JUGALO EN TU NAVEGADOR"</text>
                    <text x="138" y="952" font-family={FONT} font-size="24" font-weight="500"
                          letter-spacing="1.4" fill={CREAM} fill-opacity="0.76">
                        "giruagent.github.io/super-enrique-world"
                    </text>
                </g>

                <g opacity={if chapter == 5 { "0" } else { "1" }}>
                    <text x="145" y="985" font-family={FONT} font-size="21" font-weight="700"
                          letter-spacing="4" fill={CREAM} fill-opacity="0.65">
                        {format!("SUPER ENRIQUE WORLD   /   0{}", chapter + 1)}
                    </text>
                </g>

                <rect width={WIDTH} height={HEIGHT} fill="#050814" opacity={1.0 - fade} />
            </svg>
        )
    }
}
