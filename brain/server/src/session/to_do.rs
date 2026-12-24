//! The user's own list of what they have to do. A model puts on it what they tell
//! it, and takes off what they have done.

use dardo_kernel::config::ToDo;
use dardo_lines::called::fit;
use dardo_text::text::{len, lower, squash};

/// In characters. What is longer is a text, and nobody reads that in a list.
const LONGEST: usize = 200;

/// They have to do this. The error is for the model.
pub fn put(own: &ToDo, what: &str) -> Result<String, String> {
    let what = squash(what);
    if what.is_empty() {
        return Err("nothing is said of what they have to do: write it in a few words".into());
    }
    if len(&what) > LONGEST {
        return Err("that is too long for their list: write it in a few words".into());
    }
    own.change(|all| {
        // Whoever says it twice has to do it once.
        all.retain(|one| lower(one) != lower(&what));
        all.push(what);
    });
    Ok("ok".into())
}

/// They have done it, or no longer want it. Some of its words are enough. What this
/// answers is for the model.
pub fn take_off(own: &ToDo, what: &str) -> Result<String, String> {
    own.change(|all| match the_one(what, all) {
        Ok(at) => Ok(format!("ok, it was: {}", all.remove(at))),
        Err(why) => Err(format!("{why}. {}", told(all))),
    })
}

/// Which of all these they mean, by some of its words. The error is for the model.
pub fn the_one(words: &str, all: &[String]) -> Result<usize, &'static str> {
    let best = all.iter().filter_map(|one| fit(words, one)).min();
    let mut meant = (0..all.len()).filter(|at| best.is_some() && fit(words, &all[*at]) == best);
    match (meant.next(), meant.next()) {
        (Some(at), None) => Ok(at),
        (Some(_), _) => Err("more than one has these words"),
        (None, _) => Err("none has these words"),
    }
}

/// What is on it, for the model.
pub fn told(all: &[String]) -> String {
    if all.is_empty() {
        return "Nothing is on their list".into();
    }
    let lines = (1..).zip(all).map(|(number, one)| format!("\n{number}. {one}"));
    format!("On their list:{}", lines.collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(all: &[&str]) -> ToDo {
        let own = ToDo::default();
        own.set(all.iter().map(|one| (*one).into()).collect());
        own
    }

    #[test]
    fn what_they_have_to_do_is_there_once() {
        let own = list(&["Comprar leche", "Llamar al dentista"]);
        assert_eq!(put(&own, " comprar\n leche "), Ok("ok".into()));
        assert_eq!(own.list(), ["Llamar al dentista", "comprar leche"]);
        for no_task in ["", " \n", &"y más ".repeat(LONGEST)] {
            assert!(put(&own, no_task).is_err(), "{no_task:?}");
        }
        assert_eq!(own.list().len(), 2);
    }

    #[test]
    fn what_they_have_done_is_found_by_its_words() {
        for (said, done) in [
            ("leche", "Comprar leche"),
            ("comprar cafe", "Comprar café"),
            ("al dentista", "Llamar al dentista"),
            ("Comprar", "Comprar"),
        ] {
            let own = list(&["Comprar", "Comprar leche", "Comprar café", "Llamar al dentista"]);
            assert_eq!(take_off(&own, said), Ok(format!("ok, it was: {done}")), "{said}");
            assert!(!own.list().contains(&done.into()) && own.list().len() == 3, "{said}");
        }
    }

    #[test]
    fn the_model_hears_what_there_is_when_it_is_not_clear() {
        let own = list(&["Comprar leche", "Comprar café"]);
        let there = "On their list:\n1. Comprar leche\n2. Comprar café";
        assert_eq!(told(&own.list()), there);
        for (said, why) in [
            ("comprar", "more than one has these words"),
            ("gimnasio", "none has these words"),
        ] {
            assert_eq!(take_off(&own, said), Err(format!("{why}. {there}")));
        }
        assert_eq!(own.list().len(), 2);
        assert!(take_off(&list(&[]), "leche").is_err_and(|why| why.ends_with("Nothing is on their list")));
    }
}
