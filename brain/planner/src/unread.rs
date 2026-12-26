//! What a model and the user hear of a text that Claude Code keeps for later.
//! Who is told that it was sent waits for an answer to it.

use dardo_language::Texts;
use dardo_protocol::brain::Unread;

const QUEUED: &str = "Claude Code is busy: what was sent waits in its queue and goes by itself when it is through. Tell \
                      them that, never that it was sent. If they ask for it while it waits there, ctrl+x and then \
                      ctrl+s send it now and break off its answer.";
const COMPACTING: &str = "Claude Code is summarizing its conversation, which it calls compacting. It reads nothing until \
                          that is done, and that can take some minutes. What was sent waits in its queue and goes by \
                          itself then. Tell them that in plain words, and that they hear of it once it has gone. Never \
                          say that it was sent. No key sends it before that, so press none.";
const SENDING: &str = "Claude Code has not taken it: it is still in the box or in the queue. Do not say that it was \
                       sent. Look first.";

const ASKING: &str = "Claude Code has not reacted to the answer yet: its question is still there. The key waits for it \
                      and counts as soon as it reacts. Press no other key for it, and do not say that it is answered: \
                      tell them that it has not reacted yet.";

/// For the user, where no model says it. Once it is no longer so, `gone` says that.
pub fn told_unread(unread: Unread, texts: &Texts) -> &'static str {
    let says = &texts.meanwhile;
    match unread {
        Unread::Queued => says.queued,
        Unread::Compacting => says.compacting,
        Unread::Sending => says.not_gone,
        Unread::Asking => says.no_reaction,
    }
}

/// For a model.
pub fn why_unread(unread: Unread) -> &'static str {
    match unread {
        Unread::Queued => QUEUED,
        Unread::Compacting => COMPACTING,
        Unread::Sending => SENDING,
        Unread::Asking => ASKING,
    }
}
