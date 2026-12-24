//! What the user asked for lately and what came of it, for as long as the app
//! runs, and what the brain is still at. The brain tells it, and nothing of it is
//! written here: only a record is on the disk, and they say whether there is one.

use std::io;
use std::sync::Arc;

use dardo_data::Record;
use dardo_protocol::brain::{End, Order, OrderBegan};

/// Nobody looks through more of them.
const KEPT: usize = 200;

#[derive(Debug, Clone, Default)]
pub struct Orders {
    /// From the one that they said last. Whoever shows them has the list as it
    /// was when they looked.
    over: Arc<Vec<Order>>,
    /// Those that go on, as they came.
    open: Vec<OrderBegan>,
}

impl Orders {
    /// The last ones of a record.
    pub fn of(record: &Record) -> io::Result<Orders> {
        let last = record.all()?.into_iter().rev().map(Order::from);
        let mut orders = Orders::default();
        last.filter(is_shown).take(KEPT).for_each(|order| orders.add(order));
        Ok(orders)
    }

    pub fn all(&self) -> Arc<Vec<Order>> {
        self.over.clone()
    }

    /// The last one of those that go on. One that takes long goes on beside
    /// what they say meanwhile.
    pub fn goes_on(&self) -> Option<OrderBegan> {
        self.open.last().cloned()
    }

    /// One more goes on, or has other words now.
    pub fn begin(&mut self, order: OrderBegan) {
        self.open.retain(|other| other.at != order.at);
        self.open.push(order);
    }

    /// Nobody works for those that went on: their session is over.
    pub fn end(&mut self) {
        self.open.clear();
    }

    /// One more is over. What they said after it can be over already.
    pub fn add(&mut self, order: Order) {
        self.open.retain(|open| open.at != order.at);
        // The record may have it, too.
        if !is_shown(&order) || self.over.contains(&order) {
            return;
        }
        let orders = Arc::make_mut(&mut self.over);
        let place = orders.partition_point(|other| other.at > order.at);
        orders.insert(place, order);
        orders.truncate(KEPT);
    }

    /// Whether nobody works for them any more, now that one of them `ended` so. What
    /// they went on from goes on, and who stops it by hand has what is there.
    pub fn are_over(&self, ended: End) -> bool {
        self.open.is_empty() && !matches!(ended, End::WentOn | End::ByEsc | End::ByHand)
    }

    pub fn join(&mut self, others: Orders) {
        others.over.iter().for_each(|order| self.add(order.clone()));
    }
}

/// Whether something was done or said for it, or should have been. What was for
/// somebody else in the room is none of theirs. And what they went on from
/// before anything was done is in the next one, in the words of both.
fn is_shown(order: &Order) -> bool {
    let did_something = !order.did.is_empty();
    match order.ended {
        End::Silent => false,
        // Nobody goes on with what another program asked for.
        End::WentOn => did_something || order.who.is_some(),
        End::Failed => true,
        _ => did_something || !order.said.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use dardo_data::{Did, Entry, Moment, Times};
    use dardo_protocol::brain::{By, OrderLine};

    use super::*;

    fn order(at: f64, said: &str, ended: End) -> Order {
        Order {
            at,
            said: said.into(),
            by: By::Voice,
            who: None,
            app: None,
            did: vec![],
            ended,
            why: None,
            took_ms: 900,
        }
    }

    fn with_a_line(order: Order) -> Order {
        let line = OrderLine {
            line: "press tab".into(),
            wrote: None,
            on: None,
            how: "ok".into(),
            after_ms: 400,
            seen: None,
        };
        Order {
            did: vec![line],
            ..order
        }
    }

    fn all(orders: impl IntoIterator<Item = Order>) -> Orders {
        let mut all = Orders::default();
        orders.into_iter().for_each(|order| all.add(order));
        all
    }

    fn said(orders: &Orders) -> Vec<&str> {
        orders.over.iter().map(|order| &*order.said).collect()
    }

    #[test]
    fn what_takes_long_goes_on_beside_what_they_say_meanwhile() {
        let mut orders = Orders::default();
        let goes_on = |orders: &Orders| orders.goes_on().map(|order| order.said);
        for (at, said) in [(1.0, "find a train"), (2.0, "next"), (2.0, "next tab")] {
            orders.begin(OrderBegan {
                at,
                said: said.into(),
                who: None,
            });
            assert_eq!(goes_on(&orders).as_deref(), Some(said));
        }
        // Also of one that nobody shows.
        orders.add(order(2.0, "next tab", End::Silent));
        assert_eq!(goes_on(&orders).as_deref(), Some("find a train"));
        orders.add(order(1.0, "find a train", End::Done));
        assert_eq!((goes_on(&orders), said(&orders)), (None, vec!["find a train"]));
    }

    #[test]
    fn they_are_over_with_the_last_one_unless_they_say_more_or_take_over() {
        let mut orders = Orders::default();
        for (ended, is_so) in [
            (End::Done, true),
            (End::Asked, true),
            (End::Silent, true),
            (End::Failed, true),
            (End::ByVoice, true),
            (End::Stopped, true),
            (End::WentOn, false),
            (End::ByEsc, false),
            (End::ByHand, false),
        ] {
            assert_eq!(orders.are_over(ended), is_so, "{ended:?}");
        }
        orders.begin(OrderBegan {
            at: 1.0,
            said: "find a train".into(),
            who: None,
        });
        assert!(!orders.are_over(End::Done), "that one goes on");
    }

    #[test]
    fn they_are_there_as_they_were_said() {
        let orders = all([
            order(2.0, "next tab", End::Done),
            order(3.0, "scroll down", End::Done),
            order(1.0, "send Ana the report", End::ByEsc),
        ]);
        assert_eq!(said(&orders), ["scroll down", "next tab", "send Ana the report"]);
    }

    #[test]
    fn what_was_for_somebody_else_is_none_and_what_went_on_is_in_the_next_one() {
        for (said, ended, without, with) in [
            ("and then she said", End::Silent, false, false),
            ("open Notes", End::WentOn, false, true),
            ("open Notes", End::Done, true, true),
            ("open Notes", End::Asked, true, true),
            ("open Notes", End::ByVoice, true, true),
            // Nobody knows what they said.
            ("", End::Failed, true, true),
            ("", End::ByEsc, false, true),
            ("", End::Done, false, true),
        ] {
            let is_there = |order: Order| !all([order]).over.is_empty();
            let order = order(1.0, said, ended);
            assert_eq!(
                (is_there(order.clone()), is_there(with_a_line(order))),
                (without, with),
                "{said:?} {ended:?}"
            );
        }
    }

    /// It is in no next one.
    #[test]
    fn what_another_program_asked_for_is_there_when_they_went_on() {
        let asked = Order {
            who: Some("Claude Code".into()),
            ..order(1.0, "open the budget", End::WentOn)
        };
        assert_eq!(said(&all([asked])), ["open the budget"]);
    }

    /// It goes on by itself with what had to wait for something else.
    #[test]
    fn what_it_took_up_again_is_there_with_what_came_of_it() {
        let went_on = order(1.0, "check the box", End::WentOn);
        let again = with_a_line(Order {
            by: By::Again,
            ..order(3.0, "check the box", End::Done)
        });
        let orders = all([went_on, order(2.0, "next tab", End::Done), again]);
        assert_eq!(said(&orders), ["check the box", "next tab"]);
    }

    #[test]
    fn the_oldest_make_room() {
        let many = |n: usize| order(n as f64, &n.to_string(), End::Done);
        let mut orders = all((0..250).map(many));
        assert_eq!(
            (orders.over.len(), said(&orders)[0], said(&orders)[199]),
            (200, "249", "50")
        );
        orders.add(many(3));
        assert_eq!((orders.over.len(), said(&orders)[199]), (200, "50"));
    }

    #[tokio::test(flavor = "local")]
    async fn what_a_record_has_is_there_once() {
        let home = tempfile::tempdir().unwrap();
        let record = Record::in_folder(home.path());
        assert!(Orders::of(&record).unwrap().over.is_empty(), "there is none yet");
        record.keep(true);
        let entry = |at: &str, said: &str, ended: End| Entry {
            at: at.parse::<Moment>().unwrap(),
            said: said.into(),
            by: By::Typed,
            who: None,
            app: Some("Mail".into()),
            did: vec![Did::ran("type \"hunter2\"", None, 700)],
            ended,
            why: None,
            ms: Times::default(),
            talk_ms: None,
            changed: None,
        };
        let last = entry("2099-12-23T10:00:07.123+01:00", "next tab", End::Done);
        for entry in [
            entry("2099-12-23T10:00:09.000+01:00", "scroll down", End::Done),
            // It took longer than what they said after it.
            entry("2099-12-23T10:00:01.000+01:00", "tidy up", End::Failed),
            entry("2099-12-23T10:00:03.000+01:00", "and then she said", End::Silent),
            last.clone(),
        ] {
            record.add(entry);
        }
        // The brain tells of it while somebody reads the record.
        let mut orders = all([Order::from(last)]);
        orders.join(Orders::of(&record).unwrap());
        assert_eq!(said(&orders), ["scroll down", "next tab", "tidy up"]);
    }
}
