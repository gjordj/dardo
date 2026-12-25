//! A pick in the menu of a list, and what the list says after it.

use super::*;

const LIST: Rect = Rect::new(140.0, 110.0, 100.0, 20.0);
const BESIDE: Rect = Rect::new(300.0, 110.0, 100.0, 20.0);
/// How long a browser says the old choice once the menu has closed.
const LATE: Duration = Duration::from_millis(40);
/// And how long it has to say the new one.
const PATIENCE: Duration = Duration::from_millis(300);

fn list(says: &str) -> Arc<FakeElement> {
    FakeElement::new("AXPopUpButton").of(NOTES).placed(LIST).holding(says)
}

fn menu() -> Arc<FakeElement> {
    let menu = FakeElement::new("AXMenu").of(NOTES);
    menu.placed(Rect::new(140.0, 140.0, 100.0, 80.0)).around(&[item()])
}

fn keys(keys: &[Key]) -> Order {
    Order::Act(Action::Press(keys.to_vec()))
}

/// Notes with a menu open and this in its window, the last one with the keys.
fn world_with(elements: &[Arc<FakeElement>]) -> World {
    let world = world_with_menu();
    let all: Vec<_> = [menu()].into_iter().chain(elements.iter().cloned()).collect();
    world.show(&all);
    world
}

impl World {
    /// The menu closes after the pick, and a moment later the list says this.
    fn picks(&mut self, pick: Order, list: &Arc<FakeElement>, says: &'static str) -> Option<String> {
        let list = list.clone();
        let closing = later(self, move |desk| {
            desk.close_window(MENU);
            thread::spawn(move || {
                thread::sleep(LATE);
                drop(list.holding(says));
            });
        });
        let done = self.run(pick, &only_notes(Mode::Drive)).unwrap();
        closing.join().unwrap();
        done.chosen
    }
}

/// The model would take the old one for a pick that went wrong, and pick again.
#[test]
fn a_list_is_never_told_with_what_it_said_before() {
    for pick in [
        using(use_of(&item(), Deed::Press)),
        Order::Act(click(INSIDE)),
        keys(&["return"]),
        keys(&["space"]),
    ] {
        let list = list("Spain");
        let mut world = world_with(std::slice::from_ref(&list));
        assert_eq!(world.picks(pick, &list, "France").as_deref(), Some("France"));
    }
}

/// A picture may show the choice before the app says it.
#[test]
fn the_wait_for_the_list_makes_no_picture_too_old() {
    let list = list("Spain");
    let mut world = world_with(std::slice::from_ref(&list));
    let closing = later(&world, |desk| desk.close_window(MENU));
    let done = world.run(Order::Act(click(INSIDE)), &only_notes(Mode::Drive)).unwrap();
    let closed = closing.join().unwrap();
    assert!(done.at < closed + PATIENCE, "{:?}", done.at - closed);
}

/// A page may write it in its own way, or not take the choice at all.
#[test]
fn what_a_list_says_after_a_while_is_told_as_it_is() {
    for says in ["FR", "Spain"] {
        let list = list("Spain");
        let mut world = world_with(std::slice::from_ref(&list));
        let start = Instant::now();
        let chosen = world.picks(Order::Act(click(INSIDE)), &list, says);
        assert_eq!(chosen.as_deref(), Some(says));
        assert!(start.elapsed() >= PATIENCE);
    }
}

/// In a plain window the keys stay where they were.
#[test]
fn a_list_without_the_keys_is_the_one_that_was_clicked() {
    for role in ["AXTextField", "AXComboBox"] {
        let (list, other) = (list("Spain"), to_write_in(role).holding("Fr").placed(BESIDE));
        let mut world = world_with(&[list.clone(), other]);
        world.act(click(LIST.center()), &only_notes(Mode::Drive)).unwrap();
        // Arrows walk in its menu.
        world
            .act(Action::Press(vec!["down"]), &only_notes(Mode::Drive))
            .unwrap();
        let chosen = world.picks(Order::Act(click(INSIDE)), &list, "France");
        assert_eq!(chosen.as_deref(), Some("France"));
    }
}

/// Tab went on to another list, whatever was clicked before.
#[test]
fn after_a_key_that_leads_elsewhere_it_is_the_list_with_the_keys() {
    let (clicked, list) = (list("Monday"), list("Spain").placed(BESIDE));
    let mut world = world_with(&[clicked, list.clone()]);
    world.act(click(LIST.center()), &only_notes(Mode::Drive)).unwrap();
    world.act(Action::Press(vec!["tab"]), &only_notes(Mode::Drive)).unwrap();
    let chosen = world.picks(keys(&["return"]), &list, "France");
    assert_eq!(chosen.as_deref(), Some("France"));
}

/// As one that a button opens while a list has the keys.
#[test]
fn the_menu_of_something_else_says_nothing_of_a_list() {
    let list = list("Spain");
    let mut world = world_with(&[button().placed(BESIDE), list.clone()]);
    world.act(click(BESIDE.center()), &only_notes(Mode::Drive)).unwrap();
    assert_eq!(world.picks(Order::Act(click(INSIDE)), &list, "France"), None);
    let mut without = world_with(&[field()]);
    assert_eq!(without.picks(keys(&["return"]), &list, "France"), None);
}

#[test]
fn nothing_is_chosen_while_another_menu_opens() {
    let list = list("Spain");
    let mut world = world_with(std::slice::from_ref(&list));
    let desk = world.desk.clone();
    world.sent.after(1, move || {
        desk.float_window(8, NOTES, Rect::new(240.0, 140.0, 100.0, 80.0))
    });
    let done = world.act(click(INSIDE), &only_notes(Mode::Drive)).unwrap();
    assert_eq!(done.chosen, None);
}

#[test]
fn a_stop_ends_the_wait_for_a_list() {
    let list = list("Spain");
    let mut world = world_with(std::slice::from_ref(&list));
    let brake = world.brake.clone();
    let stopping = later(&world, move |desk| {
        desk.close_window(MENU);
        thread::sleep(3 * LOOK);
        brake.pull();
    });
    let done = world.act(click(INSIDE), &only_notes(Mode::Drive)).unwrap();
    let stopped = stopping.join().unwrap();
    assert_eq!(done.chosen, None, "nobody waits for it any more");
    assert!(stopped.elapsed() < PATIENCE - 3 * LOOK);
}

/// As in a calendar of the Mac. A page that nobody can search may have a card.
#[test]
fn a_month_in_no_page_is_that_of_no_card() {
    for (around, told) in [("AXGroup", Some("March")), ("AXWebArea", None)] {
        let list = list("January").titled("Month");
        let around = FakeElement::new(around).of(NOTES);
        let mut world = world_with(&[around.around(std::slice::from_ref(&list))]);
        world.act(click(LIST.center()), &only_notes(Mode::Drive)).unwrap();
        let chosen = world.picks(Order::Act(click(INSIDE)), &list, "March");
        assert_eq!(chosen.as_deref(), told);
    }
}

/// That of a birthday is told, and that of a card is not.
#[test]
fn what_is_chosen_in_a_list_of_a_card_is_told_to_nobody() {
    for (beside, told) in [("Card number", None), ("First name", Some("March"))] {
        let list = list("January").titled("Month");
        let page = FakeElement::new("AXWebArea").of(NOTES);
        let page = page.around(std::slice::from_ref(&list));
        let fields = Attribute::Elements(vec![field().titled(beside)]);
        let page = page.with("AXUIElementsForSearchPredicate", fields);
        let mut world = world_with(&[page]);
        world.act(click(LIST.center()), &only_notes(Mode::Drive)).unwrap();
        let chosen = world.picks(Order::Act(click(INSIDE)), &list, "March");
        assert_eq!(chosen.as_deref(), told, "{beside}");
    }
}
