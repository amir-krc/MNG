//! The screens.

use std::sync::{Arc, OnceLock};

use nullui::{
    Bitmap, Node, Theme, View, body, button, caption, column, glass, jpeg, row, scroll, slider,
    spacer, tab_bar, text_field, thumbnail, title,
};

use crate::audio;

struct Wall {
    name: &'static str,
    full: &'static [u8],
    small: &'static [u8],
}

macro_rules! wall {
    ($file:literal, $name:literal) => {
        Wall {
            name: $name,
            full: include_bytes!(concat!("../assets/walls/", $file, ".jpg")),
            small: include_bytes!(concat!("../assets/walls/", $file, "s.jpg")),
        }
    };
}

const WALLS: [Wall; 10] = [
    wall!("0", "شفق"),
    wall!("1", "سیاه‌چاله"),
    wall!("2", "پنگوئن"),
    wall!("3", "زمین"),
    wall!("4", "کهکشان و کوه"),
    wall!("5", "کهکشان و کویر"),
    wall!("6", "تپه‌ی آبی"),
    wall!("7", "قله‌ی برفی"),
    wall!("8", "فوجی"),
    wall!("9", "غروب کویر"),
];

/// Decodes a picture once. A broken one shows nothing.
fn picture(cell: &OnceLock<Arc<Bitmap>>, data: &[u8]) -> Arc<Bitmap> {
    cell.get_or_init(|| Arc::new(jpeg(data).unwrap_or_default()))
        .clone()
}

fn full(index: usize) -> Arc<Bitmap> {
    static CACHE: [OnceLock<Arc<Bitmap>>; 10] = [const { OnceLock::new() }; 10];
    picture(&CACHE[index], WALLS[index].full)
}

fn small(index: usize) -> Arc<Bitmap> {
    static CACHE: [OnceLock<Arc<Bitmap>>; 10] = [const { OnceLock::new() }; 10];
    picture(&CACHE[index], WALLS[index].small)
}

fn clock(seconds: f32) -> String {
    let whole = seconds as u32;
    format!("{}:{:02}", whole / 60, whole % 60)
}

/// The state of the player.
#[derive(Default)]
pub struct Player {
    /// 0 for the player, 1 for the wallpapers.
    pub tab: usize,
    /// The chosen wallpaper.
    pub wall: usize,
    search: String,
}

impl Player {
    fn now_playing(&self) -> Node<Self> {
        let (position, length) = audio::progress();
        let action = if audio::playing() {
            "توقف"
        } else {
            "پخش"
        };
        column([
            spacer(),
            glass([
                body("Death Is No More x Adolf"),
                caption("BLESSED MANE"),
                slider(position, 0.0..=length.max(1.0), |_, seconds| {
                    audio::seek(seconds);
                }),
                row([caption(clock(position)), spacer(), caption(clock(length))]),
                button(action, |_| audio::toggle()),
            ]),
        ])
    }

    fn wallpapers(&self) -> Node<Self> {
        let found: Vec<usize> = (0..WALLS.len())
            .filter(|index| WALLS[*index].name.contains(self.search.trim()))
            .collect();
        let rows = found.chunks(4).map(|line| {
            row(line.iter().map(|&index| {
                thumbnail(
                    small(index),
                    index == self.wall,
                    move |player: &mut Self| {
                        player.wall = index;
                    },
                )
                .key(WALLS[index].name)
            }))
        });
        let empty = found
            .is_empty()
            .then(|| body("عکسی با این نام نیست. نام دیگری بنویسید."));
        column([
            title("پس‌زمینه"),
            text_field(
                "جست‌وجوی نام عکس",
                &self.search,
                |player: &mut Self, text| {
                    player.search = text;
                },
            ),
            caption(WALLS[self.wall].name),
            scroll(rows.chain(empty)),
        ])
    }
}

impl View for Player {
    fn body(&self) -> Node<Self> {
        let page = match self.tab {
            0 => self.now_playing(),
            _ => self.wallpapers(),
        };
        column([
            page.key(format!("page {}", self.tab)),
            tab_bar(
                self.tab,
                ["پخش", "پس‌زمینه"],
                |player: &mut Self, tab| {
                    player.tab = tab;
                },
            ),
        ])
    }

    fn background(&self) -> Option<Arc<Bitmap>> {
        Some(full(self.wall))
    }

    // Glass over photographs reads best dark, whatever the system says.
    fn theme(&self, _: bool) -> Theme {
        Theme::new(true)
    }
}
