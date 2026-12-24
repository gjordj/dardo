//! What the app and the record get of an order once it is over, with small
//! pictures of what was opened for it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use dardo_data::{Entry, Record};
use dardo_protocol::brain::Order;
use dardo_protocol::ev;

use crate::session::wire::Wire;

/// So many of one order. The last ones count.
const PICTURES: usize = 6;

/// They get it when this goes: nobody works for the order any more, and nobody
/// waits for a picture for it.
pub struct Told {
    /// `None`: it was off when they gave the order. Nothing of it is kept then,
    /// also when it is on by the end.
    pub record: Option<Rc<Record>>,
    /// To an app that shows them.
    pub wire: Option<Rc<Wire>>,
    /// `None`: somebody works for it.
    entry: RefCell<Option<Entry>>,
    /// Each by the line that opened what it shows. Until then they are nowhere
    /// else. `None`: nobody may see any of this order.
    pictures: RefCell<Option<BTreeMap<usize, Vec<u8>>>>,
}

impl Told {
    pub fn new(record: Option<Rc<Record>>, wire: Option<Rc<Wire>>) -> Rc<Told> {
        Rc::new(Told {
            record,
            wire,
            entry: RefCell::default(),
            pictures: RefCell::new(Some(BTreeMap::new())),
        })
    }

    /// Somebody would see a picture, and it may be kept.
    pub fn wants_pictures(&self) -> bool {
        self.record.is_some() && self.wire.is_some()
    }

    pub fn shows(&self, line: usize, jpeg: Vec<u8>) {
        if let Some(pictures) = self.pictures.borrow_mut().as_mut() {
            pictures.insert(line, jpeg);
            if pictures.len() > PICTURES {
                pictures.pop_first();
            }
        }
    }

    /// Not what was there before, and not what comes from now on.
    pub fn shows_nothing(&self) {
        self.pictures.replace(None);
    }

    pub fn is_over(&self, entry: Entry) {
        self.entry.replace(Some(entry));
    }
}

impl Drop for Told {
    fn drop(&mut self) {
        let Some(mut entry) = self.entry.take() else { return };
        if let Some(record) = &self.record {
            for (line, jpeg) in self.pictures.take().into_iter().flatten() {
                entry.did[line].shows(record.picture(&jpeg));
            }
        }
        if let Some(wire) = &self.wire {
            wire.tell(ev::ORDER_ENDED, &Order::from(entry.clone()));
        }
        if let Some(record) = &self.record {
            record.add(entry);
        }
    }
}
