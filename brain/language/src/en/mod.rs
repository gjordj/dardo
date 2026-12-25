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

/// "one", "one and two", "one, two and three".
fn and(all: &[String]) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}
