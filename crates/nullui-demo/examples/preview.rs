//! Checks the player's screens and writes screenshots to `target/previews`.

use nullui_demo::app::Player;

fn main() -> Result<(), nullui::Error> {
    let mut host = nullui::Host::new(Player::default());
    for (name, tab, wall) in [
        ("play", 0, 0),
        ("snow", 0, 2),
        ("walls", 1, 7),
        ("fuji", 0, 8),
    ] {
        let state = host.state_mut();
        (state.tab, state.wall) = (tab, wall);
        for issue in nullui::check(&mut host) {
            println!("{name}: {issue}");
        }
        nullui::previews(&mut host, format!("target/previews/{name}"))?;
    }
    Ok(())
}
