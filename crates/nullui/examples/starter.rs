//! The template for new applications: tabs, a list, a form and a sheet.
//!
//! `cargo run -p nullui --example starter` opens the window.
//! `cargo run -p nullui --example starter -- preview` checks the design and
//! writes screenshots to `target/previews`.

use nullui::{
    Node, View, body, button, caption, card, column, link, nav_bar, row, scroll, secondary_button,
    sheet, slider, spacer, tab_bar, text_field, title, toggle,
};

const TRACKS: [(&str, &str); 6] = [
    ("Morning light", "3:12"),
    ("سلام دنیا", "4:05"),
    ("Low tide", "2:48"),
    ("North wind", "5:21"),
    ("Paper boats", "3:37"),
    ("Last train", "4:44"),
];

#[derive(Default)]
struct Player {
    tab: usize,
    open: Option<usize>,
    search: String,
    volume: f32,
    shuffle: bool,
    asking: bool,
}

impl Player {
    fn library(&self) -> Node<Self> {
        let query = self.search.to_lowercase();
        let found = TRACKS
            .iter()
            .enumerate()
            .filter(|(_, (name, _))| name.to_lowercase().contains(&query))
            .map(|(index, (name, length))| {
                link(*name, *length, move |player: &mut Self| {
                    player.open = Some(index);
                })
                .key(*name)
            });
        column([
            title("Library"),
            text_field("Search", &self.search, |player: &mut Self, text| {
                player.search = text;
            }),
            scroll([card(found)]),
        ])
    }

    fn settings(&self) -> Node<Self> {
        column([
            title("Settings"),
            card([
                row([
                    body("Shuffle"),
                    spacer(),
                    toggle(self.shuffle, |player: &mut Self, on| player.shuffle = on),
                ]),
                caption(format!("Volume {:.0}", self.volume)),
                slider(self.volume, 0.0..=100.0, |player: &mut Self, value| {
                    player.volume = value;
                }),
            ]),
            secondary_button("Reset", |player: &mut Self| player.asking = true),
            spacer(),
        ])
    }

    fn track(&self, index: usize) -> Node<Self> {
        let (name, length) = TRACKS[index];
        column([
            nav_bar("Now playing", |player: &mut Self| player.open = None),
            title(name),
            caption(length),
            spacer(),
            button("Play", |player: &mut Self| player.volume = 60.0),
        ])
    }
}

impl View for Player {
    fn body(&self) -> Node<Self> {
        if let Some(index) = self.open {
            return self.track(index);
        }
        let page = match self.tab {
            0 => self.library(),
            _ => scroll([self.settings()]),
        };
        column([
            // The page takes the space above the tab bar.
            page.key(format!("page {}", self.tab)),
            tab_bar(
                self.tab,
                ["Library", "Settings"],
                |player: &mut Self, tab| {
                    player.tab = tab;
                },
            ),
            sheet(
                self.asking,
                |player: &mut Self| player.asking = false,
                [
                    body("Reset volume and shuffle?"),
                    button("Reset settings", |player: &mut Self| {
                        player.volume = 0.0;
                        player.shuffle = false;
                        player.asking = false;
                    }),
                    secondary_button("Cancel", |player: &mut Self| player.asking = false),
                ],
            ),
        ])
    }

    fn can_go_back(&self) -> bool {
        self.open.is_some()
    }

    fn go_back(&mut self) {
        self.open = None;
    }
}

/// The application as it starts. The Android demo uses it too.
pub fn start() -> impl View {
    player()
}

fn player() -> Player {
    Player {
        volume: 40.0,
        ..Player::default()
    }
}

#[cfg(not(target_os = "android"))]
fn main() -> Result<(), nullui::Error> {
    let player = player();
    if std::env::args().nth(1).as_deref() != Some("preview") {
        return nullui::run("Starter", player);
    }
    let mut host = nullui::Host::new(player);
    let mut issues = 0;
    for (screen, open, tab, asking) in [
        ("library", None, 0, false),
        ("settings", None, 1, false),
        ("track", Some(1), 0, false),
        ("sheet", None, 1, true),
    ] {
        let state = host.state_mut();
        (state.open, state.tab, state.asking) = (open, tab, asking);
        for issue in nullui::check(&mut host) {
            println!("{screen}: {issue}");
            issues += 1;
        }
        for path in nullui::previews(&mut host, format!("target/previews/{screen}"))? {
            println!("wrote {}", path.display());
        }
    }
    println!("{issues} issues");
    Ok(())
}
