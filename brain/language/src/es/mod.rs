//! Of Spain, and as to a friend.

mod claude;
mod clock;
mod first_steps;
mod keys;
mod learn;
mod light;
mod limits;
mod list;
mod menu;
mod menu_box;
mod news;
mod notices;
mod orders;
mod sharing;
mod unseen;
mod welcome;
mod whats_new;
mod window;

pub const TEXTS: crate::Texts = crate::Texts {
    claude: claude::TEXTS,
    clock: clock::TEXTS,
    first_steps: first_steps::TEXTS,
    keys: keys::TEXTS,
    learn: learn::TEXTS,
    light: light::TEXTS,
    limits: limits::TEXTS,
    list: list::TEXTS,
    menu: menu::TEXTS,
    menu_box: menu_box::TEXTS,
    news: news::TEXTS,
    notices: notices::TEXTS,
    orders: orders::TEXTS,
    sharing: sharing::TEXTS,
    unseen: unseen::TEXTS,
    welcome: welcome::TEXTS,
    whats_new: whats_new::TEXTS,
    window: window::TEXTS,
};

/// "uno", "uno y dos", "uno, dos y tres". Before a word that begins as "i" does, it is
/// "e".
fn and(all: &[String]) -> String {
    let (first, last) = match all {
        [] => return String::new(),
        [one] => return one.clone(),
        [first @ .., last] => (first.join(", "), last),
    };
    let sound = last.to_lowercase();
    let is_i = ["i", "í", "hi", "hí"].iter().any(|begins| sound.starts_with(begins));
    // "Hielo" begins with another sound.
    let and = if is_i && !sound.starts_with("hie") { "e" } else { "y" };
    format!("{first} {and} {last}")
}

/// With a comma before what is less than one.
fn number(it: f64, digits: usize) -> String {
    format!("{it:.digits$}").replace('.', ",")
}
