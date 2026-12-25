//! One yes to several messages: the question, and what their yes is good for. It is for one
//! message to each of the people on the list that they saw, whatever the model writes.

use dardo_gate::{AskedFor, Reply, lets_go};
use dardo_kernel::job::unless;
use dardo_live::{are_alike, names_it};

use super::floor::Turn;
use super::workplace::Workplace;

/// Whoever writes to more people than that at once can look like somebody who sells something.
const MANY: usize = 10;

/// Whether they let so many messages go out, which they see on their list. `turn`: whoever
/// has it may ask them.
pub async fn asks(place: &Workplace, turn: &Turn, messages: usize) -> bool {
    let since = place.clock.now();
    let tongue = place.tongue();
    let question = tongue.pick(question(messages));
    let again = tongue.pick(still_wait(messages)).to_owned();
    let reply = unless(turn.stopped(), place.client.agrees(question, again)).await;
    turn.trace().waited(place.clock.now() - since);
    reply == Ok(Reply::Yes)
}

fn question(messages: usize) -> [String; 2] {
    if messages == 1 {
        return ["1 message. Shall I send it?".into(), "Es 1 mensaje. ¿Lo envío?".into()];
    }
    let [may, puede] = match messages > MANY {
        true => [
            ", and an account can be limited for writing nearly the same to many strangers",
            ", y por escribir casi lo mismo a muchos desconocidos te pueden limitar la cuenta",
        ],
        false => [""; 2],
    };
    [
        format!("{messages} messages{may}. Shall I send them?"),
        format!("Son {messages} mensajes{puede}. ¿Los envío?"),
    ]
}

/// What they are asked once they say yes after something else was talked of. That can have
/// been "not to Theo", so it does not say how many there are.
fn still_wait(messages: usize) -> [&'static str; 2] {
    match messages {
        1 => [
            "The message still waits. Shall I send it?",
            "El mensaje sigue esperando. ¿Lo envío?",
        ],
        _ => [
            "The messages still wait. Shall I send them?",
            "Los mensajes siguen esperando. ¿Los envío?",
        ],
    }
}

/// Their yes to a list of messages. Without anybody on it, it is good for none.
#[derive(Debug, Default)]
pub struct Agreed {
    /// Who has no message yet, in the order of the list.
    open: Vec<String>,
    /// To these one went out, and the list does not say so yet. In the order in which they
    /// went.
    went_to: Vec<String>,
    /// This one may have theirs already, and the model has to look.
    look_at: Option<String>,
    /// Who gets what is written now, when its field says so.
    reader: Option<String>,
    /// The model was about to write to this one, who was not next, and heard so.
    told_of: Option<String>,
    /// All that they said since.
    since: String,
    /// That was a no to all of it, or they want to be asked.
    waits: bool,
}

impl Agreed {
    pub fn to(open: Vec<String>) -> Agreed {
        Agreed {
            open,
            ..Agreed::default()
        }
    }

    /// The list as it is now. `open`: who has none yet, and nobody when it is another list.
    pub fn stands(&mut self, open: Vec<String>) {
        self.went_to.retain(|who| open.contains(who));
        self.look_at.take_if(|who| !open.contains(who));
        // It was put away in the middle of a message, for all that anybody knows.
        if self.open.is_empty() {
            self.look_at = open.first().cloned();
        }
        self.open = open;
        (self.reader, self.told_of) = (None, None);
    }

    /// They said this, to whomever. The one of whom they speak is on no list any more.
    pub fn hears(&mut self, words: &str) {
        self.since = format!("{}\n{words}", self.since);
        // "Wait", and then "go on".
        self.waits = !lets_go(words) && (self.waits || !AskedFor::in_words(words).lets_send());
    }

    /// Something is written, and nobody has said for whom.
    pub fn writes(&mut self) {
        self.reader = None;
    }

    /// It is for this one. Whether the model may write it: they are next on the list, or it
    /// was told that they are not and has looked since. `None`: nobody is left on the list.
    pub fn is_for(&mut self, who: &str) -> Option<bool> {
        let is_next = are_alike(self.open.first()?, who);
        let was_told = self.told_of.as_deref() == Some(who);
        self.told_of = (!is_next).then(|| who.into());
        self.reader = Some(who.into());
        Some(is_next || was_told)
    }

    /// Whether their yes is good for the message that goes out next.
    pub fn covers(&self) -> bool {
        let is_open = |who: &String| !self.went_to.contains(who) && !names_it(&self.since, who);
        !self.waits && self.next().is_some_and(is_open)
    }

    /// Who on the list gets that one: the first who has none, when no field says it.
    fn next(&self) -> Option<&String> {
        match &self.reader {
            Some(reader) => self.open.iter().find(|who| are_alike(who, reader)),
            None => self.open.first(),
        }
    }

    /// A message goes out, by that yes or by one of its own. Whether it is for somebody on
    /// the list.
    pub fn goes_out(&mut self) -> bool {
        let Some(who) = self.next().cloned() else {
            return false;
        };
        self.went_to.push(who.clone());
        self.look_at = Some(who);
        true
    }

    /// That one did not go out after all.
    pub fn stays(&mut self) {
        self.went_to.pop();
        self.look_at = None;
    }

    /// Who may have theirs already. The model is told that once.
    pub fn may_have_theirs(&mut self) -> Option<String> {
        self.look_at.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to(who: &[&str]) -> Vec<String> {
        who.iter().map(|who| who.to_string()).collect()
    }

    /// The next message, in a field that says who reads it, or in one that does not:
    /// whether it goes out by their yes.
    fn sends(agreed: &mut Agreed, who: Option<&str>) -> bool {
        agreed.writes();
        let is_known = who.is_none_or(|who| agreed.is_for(who) == Some(true));
        is_known && agreed.covers() && agreed.goes_out()
    }

    #[test]
    fn the_question_says_how_many_they_are() {
        for (messages, english, spanish) in [
            (1, "1 message. Shall I send it?", "Es 1 mensaje. ¿Lo envío?"),
            (4, "4 messages. Shall I send them?", "Son 4 mensajes. ¿Los envío?"),
            (10, "10 messages. Shall I send them?", "Son 10 mensajes. ¿Los envío?"),
            (
                12,
                "12 messages, and an account can be limited for writing nearly the same to many strangers. Shall I send \
                 them?",
                "Son 12 mensajes, y por escribir casi lo mismo a muchos desconocidos te pueden limitar la cuenta. ¿Los \
                 envío?",
            ),
        ] {
            assert_eq!(question(messages), [english, spanish]);
        }
    }

    #[test]
    fn it_is_good_for_one_message_to_each_of_them() {
        for says_who in [true, false] {
            let who = |who| Some(who).filter(|_| says_who);
            let mut agreed = Agreed::to(to(&["Nora", "Theo Lind", "Ada"]));
            assert!(sends(&mut agreed, who("Nora Blum")), "the field has all of her name");
            assert!(!sends(&mut agreed, who("Nora Blum")), "nobody gets two");
            agreed.stands(to(&["Theo Lind", "Ada"]));
            assert!(sends(&mut agreed, who("Theo Lind")));
            agreed.stays();
            assert!(sends(&mut agreed, who("Theo Lind")), "it had not gone out");
            agreed.stands(to(&["Ada"]));
            assert!(sends(&mut agreed, who("Ada")));
            agreed.stands(vec![]);
            assert!(!agreed.covers(), "the list is through");
        }
        assert!(!Agreed::default().covers(), "they have not said yes");
    }

    /// A click for the next chat came to nothing, or went to another one.
    #[test]
    fn what_is_for_the_next_one_goes_to_nobody_else() {
        let mut agreed = Agreed::to(to(&["Nora", "Theo", "Ada"]));
        assert!(sends(&mut agreed, Some("Nora")));
        agreed.stands(to(&["Theo", "Ada"]));
        for who in ["Nora", "Ada", "Bob"] {
            assert_eq!(agreed.is_for(who), Some(false), "{who}");
        }
        assert_eq!(agreed.is_for("Bob"), Some(true), "the model has looked");
        assert!(!agreed.covers(), "and it is on no list");
        for known in [false, true] {
            assert_eq!(agreed.is_for("Ada"), Some(known));
        }
        assert!(agreed.covers(), "she is on it");
        agreed.stands(vec![]);
        assert_eq!(agreed.is_for("Ada"), None);
    }

    #[test]
    fn whoever_may_have_theirs_is_looked_at_once() {
        let mut agreed = Agreed::to(to(&["Nora", "Theo"]));
        assert_eq!(agreed.may_have_theirs(), None, "nobody has one");
        assert!(agreed.goes_out());
        agreed.stands(to(&["Theo"]));
        assert_eq!(agreed.may_have_theirs(), None, "the list says so by now");
        assert!(agreed.goes_out());
        assert_eq!(agreed.may_have_theirs().as_deref(), Some("Theo"));
        assert_eq!(agreed.may_have_theirs(), None, "once is enough");
        assert!(!agreed.covers(), "a second one is for them to say");
        // Another list was at hand, or it was broken off and goes on.
        for mut agreed in [Agreed::to(to(&["Theo", "Ada"])), Agreed::default()] {
            agreed.stands(vec![]);
            assert!(!agreed.covers());
            agreed.stands(to(&["Theo", "Ada"]));
            assert_eq!(agreed.may_have_theirs().as_deref(), Some("Theo"));
            assert!(agreed.covers(), "and then it goes on");
            agreed.stands(vec![]);
            agreed.stands(to(&["Theo", "Ada"]));
            agreed.stands(to(&["Ada"]));
            assert_eq!(agreed.may_have_theirs(), None, "it has looked");
        }
    }

    #[test]
    fn what_they_say_since_can_take_it_back() {
        for (words, covers) in [
            (&["qué tal va?"][..], [true, true]),
            (&["a Nora no"], [false, true]),
            (&["don't send one to Theo"], [false, false]),
            (&["espera"], [false, false]),
            (&["espera", "gracias"], [false, false]),
            (&["espera", "sigue"], [true, true]),
            (&["a Theo no", "vale, sigue"], [true, false]),
            (&["pregúntame antes"], [false, false]),
        ] {
            let mut agreed = Agreed::to(to(&["Nora", "Theo"]));
            words.iter().for_each(|words| agreed.hears(words));
            let mut is = vec![agreed.covers()];
            agreed.stands(to(&["Theo"]));
            is.push(agreed.covers());
            assert_eq!(is, covers, "{words:?}");
        }
    }
}
