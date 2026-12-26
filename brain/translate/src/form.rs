//! Which form a word has after a number. English has two, "1 step" and "2 steps", and another
//! language can have one or six. Each has its rules in its file, as Unicode writes them:
//! `n % 10 = 2..4 and n % 100 != 12..14`.

use crate::line::Place;

/// Of a text: `seconds.one` and `seconds.other` are two forms of `seconds`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Form {
    /// The text has but one, and no number changes it.
    Alone,
    /// Nobody and nothing is there to be filled in, or none to be counted.
    Nothing,
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

/// The highest number that a rule is tried with. What only millions have in some languages,
/// no text needs.
const HIGHEST: u64 = 200;

impl Form {
    const NAMED: [(&'static str, Form); 7] = [
        ("none", Form::Nothing),
        ("zero", Form::Zero),
        ("one", Form::One),
        ("two", Form::Two),
        ("few", Form::Few),
        ("many", Form::Many),
        ("other", Form::Other),
    ];

    /// The place of the text, and which form of it is there.
    pub fn split(place: &[String]) -> (&[String], Form) {
        let named = |last: &String| Form::NAMED.into_iter().find(|(name, _)| name == last);
        match place.split_last().and_then(|(last, text)| Some((text, named(last)?.1))) {
            Some((text, form)) => (text, form),
            None => (place, Form::Alone),
        }
    }

    /// The place of this form of the text there.
    pub fn of(self, text: &[String]) -> Place {
        let name = Form::NAMED.into_iter().find(|(_, form)| *form == self);
        let name = name.map(|(name, _)| name.to_owned());
        text.iter().cloned().chain(name).collect()
    }
}

/// When a word has a form: all of one of these are so.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule(Vec<Vec<Is>>);

/// The number, or what is left of it, is among these, or it is not.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Is {
    left_of: Option<u64>,
    so: bool,
    among: Vec<(u64, u64)>,
}

/// Those of a language, in the order in which they are asked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Rules(Vec<(Form, Rule)>);

impl Rules {
    /// `name`: of a form. The first rule that holds counts.
    pub fn add(&mut self, name: &str, rule: &str) -> Result<(), String> {
        let form = match Form::split(&[name.to_owned()]) {
            (_, form @ (Form::Zero | Form::One | Form::Two | Form::Few | Form::Many)) => form,
            _ => return Err(format!("{name} is no form with a rule")),
        };
        self.0.push((form, Rule::read(rule)?));
        Ok(())
    }

    pub fn of(&self, number: u64) -> Form {
        let first = self.0.iter().find(|(_, rule)| rule.holds(number));
        first.map_or(Form::Other, |(form, _)| *form)
    }

    /// The forms that a text with a number needs, and the numbers that each is for.
    pub fn needed(&self) -> Vec<(Form, Vec<u64>)> {
        let forms = self.0.iter().map(|(form, _)| *form).chain([Form::Other]);
        let numbers = |form: Form| {
            (0..=HIGHEST)
                .filter(|number| self.of(*number) == form)
                .collect::<Vec<_>>()
        };
        let forms = forms.map(|form| (form, numbers(form)));
        forms.filter(|(_, numbers)| !numbers.is_empty()).collect()
    }

    /// Which of the forms in [`Self::needed`] a number has, as the program asks it.
    pub fn rust(&self) -> String {
        if self.0.is_empty() {
            return "|_| 0".into();
        }
        let needed = self.needed();
        let last = needed.len() - 1;
        let place = |form: Form| needed.iter().position(|(other, _)| *other == form).unwrap_or(last);
        let asked = self
            .0
            .iter()
            .map(|(form, rule)| format!("if {} {{ {} }} else ", rule.rust(), place(*form)));
        format!("|n| {}{{ {} }}", asked.collect::<String>(), place(Form::Other))
    }
}

impl Rule {
    fn read(written: &str) -> Result<Rule, String> {
        let all = |all: &str| all.split(" and ").map(Is::read).collect::<Result<Vec<_>, _>>();
        written.split(" or ").map(all).collect::<Result<_, _>>().map(Rule)
    }

    fn holds(&self, number: u64) -> bool {
        self.0.iter().any(|all| all.iter().all(|is| is.holds(number)))
    }

    fn rust(&self) -> String {
        let all = |all: &Vec<Is>| all.iter().map(Is::rust).collect::<Vec<_>>().join(" && ");
        self.0.iter().map(all).collect::<Vec<_>>().join(" || ")
    }
}

impl Is {
    fn read(written: &str) -> Result<Is, String> {
        let wrong = || format!("{written:?} is no rule such as n % 10 = 2..4");
        let number = |text: &str| text.trim().parse::<u64>().map_err(|_| wrong());
        let (so, sides) = match written.split_once("!=") {
            Some(sides) => (false, sides),
            None => (true, written.split_once('=').ok_or_else(wrong)?),
        };
        let left_of = match sides.0.trim().strip_prefix('n').ok_or_else(wrong)?.trim() {
            "" => None,
            left => Some(number(left.strip_prefix('%').ok_or_else(wrong)?)?),
        };
        if left_of == Some(0) {
            return Err(wrong());
        }
        let among = sides.1.split(',').map(|part| {
            let (from, to) = part.split_once("..").unwrap_or((part, part));
            Ok((number(from)?, number(to)?))
        });
        let among = among.collect::<Result<_, String>>()?;
        Ok(Is { left_of, so, among })
    }

    fn holds(&self, number: u64) -> bool {
        let number = self.left_of.map_or(number, |of| number % of);
        self.among.iter().any(|(from, to)| (*from..=*to).contains(&number)) == self.so
    }

    fn rust(&self) -> String {
        let number = self.left_of.map_or("n".to_owned(), |of| format!("n % {of}"));
        let among: Vec<_> = self.among.iter().map(|(from, to)| format!("{from}..={to}")).collect();
        let not = if self.so { "" } else { "!" };
        format!("{not}matches!({number}, {})", among.join(" | "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POLISH: [(&str, &str); 3] = [
        ("one", "n = 1"),
        ("few", "n % 10 = 2..4 and n % 100 != 12..14"),
        ("many", "n != 1 and n % 10 = 0,1 or n % 10 = 5..9 or n % 100 = 12..14"),
    ];

    fn read(written: &[(&str, &str)]) -> Result<Rules, String> {
        let mut rules = Rules::default();
        for (name, rule) in written {
            rules.add(name, rule)?;
        }
        Ok(rules)
    }

    #[test]
    fn a_number_has_the_form_that_its_rule_says() {
        let rules = read(&POLISH).unwrap();
        for (number, form) in [
            (0, Form::Many),
            (1, Form::One),
            (2, Form::Few),
            (4, Form::Few),
            (5, Form::Many),
            (12, Form::Many),
            (21, Form::Many),
            (22, Form::Few),
            (112, Form::Many),
        ] {
            assert_eq!(rules.of(number), form, "{number}");
        }
    }

    #[test]
    fn a_text_needs_the_forms_that_some_number_has() {
        let needed = |rules: &[(&str, &str)]| {
            let needed = read(rules).unwrap().needed();
            needed
                .into_iter()
                .map(|(form, numbers)| (form, numbers.len()))
                .collect::<Vec<_>>()
        };
        assert_eq!(needed(&[]), [(Form::Other, 201)], "as in Japanese");
        assert_eq!(needed(&[("one", "n = 1")]), [(Form::One, 1), (Form::Other, 200)]);
        let polish = needed(&POLISH);
        let forms: Vec<_> = polish.into_iter().map(|(form, _)| form).collect();
        assert_eq!(
            forms,
            [Form::One, Form::Few, Form::Many],
            "no number is left for another"
        );
    }

    #[test]
    fn the_program_asks_the_same() {
        assert_eq!(Rules::default().rust(), "|_| 0");
        assert_eq!(
            read(&POLISH[..2]).unwrap().rust(),
            "|n| if matches!(n, 1..=1) { 0 } else if matches!(n % 10, 2..=4) && !matches!(n % 100, 12..=14) { 1 } \
             else { 2 }"
        );
    }

    #[test]
    fn what_is_no_rule_is_said() {
        for (name, rule) in [
            ("one", "i = 1"),
            ("one", "n % 0 = 1"),
            ("one", "n is 1"),
            ("some", "n = 1"),
            ("other", "n = 1"),
        ] {
            assert!(read(&[(name, rule)]).is_err(), "{name}: {rule}");
        }
    }

    #[test]
    fn the_last_name_of_a_place_can_be_a_form() {
        let place = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        let few = place(&["window", "seconds", "few"]);
        assert_eq!(Form::split(&few), (&few[..2], Form::Few));
        assert_eq!(Form::Few.of(&few[..2]), few);
        let alone = place(&["window", "others"]);
        assert_eq!(Form::split(&alone), (&alone[..], Form::Alone));
        assert_eq!(Form::Alone.of(&alone), alone);
    }
}
