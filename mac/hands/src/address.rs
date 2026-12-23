//! Which page a link is of, next to the address that a browser shows.

use freefall_lines::called::fit;
use freefall_lines::links::decoded;

/// The fewest letters and digits of an id. Figma's have 22.
const ID: usize = 16;

/// Second names that many countries share out, as in "bbc.co.uk".
const SHARED: [&str; 8] = ["ac", "co", "com", "edu", "gob", "gov", "net", "org"];

/// What of an address says which page it is.
struct Address {
    host: String,
    path: Vec<String>,
    /// The names and values after the `?`.
    asks: Vec<(String, String)>,
    /// What is after the `#`, when it is a page of its own and no place in one.
    inside: Option<String>,
}

impl Address {
    /// `None`: it is not of a page of the web.
    fn of(address: &str) -> Option<Address> {
        let (scheme, rest) = address.trim().split_once("://")?;
        let usual_port = match scheme.to_ascii_lowercase().as_str() {
            "http" => ":80",
            "https" => ":443",
            _ => return None,
        };
        let (rest, inside) = rest.split_once('#').unwrap_or((rest, ""));
        let (rest, asks) = rest.split_once('?').unwrap_or((rest, ""));
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        let host = host.to_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host);
        let host = host.strip_suffix(usual_port).unwrap_or(host);
        // Google Mail has "#inbox" and "#sent", which look like places in a page.
        let is_a_page = inside.starts_with('!') || inside.contains('/') || host == "mail.google.com";
        let asks = asks.split('&').filter(|asked| !asked.is_empty()).map(|asked| {
            let (name, value) = asked.split_once('=').unwrap_or((asked, ""));
            (filled_in(name), filled_in(value))
        });
        Some(Address {
            host: host.into(),
            path: path.split('/').filter(|part| !part.is_empty()).map(plain).collect(),
            asks: asks.collect(),
            inside: (is_a_page && !inside.is_empty()).then(|| filled_in(inside)),
        })
    }

    /// The parameters that say which page it is, and not where in it or who sent somebody there.
    fn asks(&self) -> impl Iterator<Item = &(String, String)> {
        let tells = |name: &str| !name.starts_with("utm_") && !["node-id", "t"].contains(&name);
        self.asks.iter().filter(move |(name, _)| tells(name))
    }

    /// It leads to a site and names no page of it, as `https://mail.google.com`.
    fn is_front_door(&self) -> bool {
        self.path.is_empty() && self.asks().next().is_none() && self.inside.is_none()
    }

    /// The ids of the document that it is of.
    fn ids(&self) -> Vec<&str> {
        let inside = self.inside.iter().flat_map(|inside| inside.split('/'));
        self.path
            .iter()
            .map(String::as_str)
            .chain(inside)
            .filter(|part| has_id(part))
            .collect()
    }
}

pub fn is_page(link: &str) -> bool {
    Address::of(link).is_some()
}

/// Whether the page at that address is the one of the link. What the link says has to be in the address, which may say
/// more.
pub fn is_same_page(link: &str, address: &str) -> bool {
    let (Some(link), Some(address)) = (Address::of(link), Address::of(address)) else {
        return false;
    };
    link.host == address.host
        && is_same_path(&link.path, &address.path)
        && link.asks().all(|asked| address.asks.contains(asked))
        && link
            .inside
            .as_ref()
            .is_none_or(|inside| address.inside.as_ref() == Some(inside))
}

/// Whether that is where the link led when it opened. A link to a site leads to a page of it that has a longer address.
pub fn leads_to(link: &str, address: &str) -> bool {
    is_same_page(link, address)
        || Address::of(link).filter(Address::is_front_door).is_some_and(|link| {
            let address = Address::of(address);
            address.is_some_and(|address| address.host == link.host)
        })
}

/// Whether the page of the link can take the place of the one at that address: they are of one site, and neither is a
/// document that the other is not. Of two documents the user may want both.
pub fn can_replace(link: &str, address: &str) -> bool {
    let (Some(link), Some(address)) = (Address::of(link), Address::of(address)) else {
        return false;
    };
    link.host == address.host && link.ids() == address.ids()
}

/// Whether a browser writes the address so in its field. Chrome leaves out the scheme and the "www.", and has letters in
/// place of their codes.
pub fn is_written_so(address: &str, written: &str) -> bool {
    let short = |text: &str| {
        let rest = ["https://", "http://"]
            .iter()
            .find_map(|scheme| text.strip_prefix(scheme));
        let rest = rest.unwrap_or(text);
        let rest = rest.strip_prefix("www.").unwrap_or(rest);
        plain(rest.strip_suffix('/').unwrap_or(rest))
    };
    short(address) == short(written)
}

/// Whether a tab of that name may have the page: the name has that of the site, and all words of the end of its path.
pub fn may_be_called(link: &str, name: &str) -> bool {
    let Some(address) = Address::of(link) else { return false };
    let has = |word: &str| fit(word, name).is_some();
    let words = address
        .path
        .last()
        .map(|last| last.split(|c: char| !c.is_alphanumeric()));
    let words: Vec<&str> = words.into_iter().flatten().filter(|word| !word.is_empty()).collect();
    !words.is_empty() && site(&address.host).is_some_and(has) && words.into_iter().all(has)
}

/// The same, or one goes on where the other ends: with an id that is only its name.
fn is_same_path(a: &[String], b: &[String]) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    long.starts_with(short) && (long.len() == short.len() || short.iter().any(|part| has_id(part)))
}

/// Such as "AbCdEf0123456789GhIjKl", and no word however long. The few ids without a digit have capitals all over.
fn has_id(part: &str) -> bool {
    let is_id = |run: &str| {
        let digits = run.bytes().filter(u8::is_ascii_digit).count();
        let capitals = run.bytes().filter(u8::is_ascii_uppercase).count();
        run.len() >= ID && (digits > 0 || capitals * 4 >= run.len())
    };
    part.split(|c: char| !c.is_ascii_alphanumeric()).any(is_id)
}

/// "figma" of "figma.com", and "bbc" of "news.bbc.co.uk".
fn site(host: &str) -> Option<&str> {
    let mut names = host.split(':').next()?.rsplit('.');
    let (country, name) = (names.next()?, names.next()?);
    match country.len() == 2 && SHARED.contains(&name) {
        true => names.next(),
        false => Some(name),
    }
}

/// As people read it.
fn plain(part: &str) -> String {
    decoded(part).unwrap_or_else(|| part.into())
}

/// The same of what a form fills in, where a plus is a space.
fn filled_in(part: &str) -> String {
    plain(&part.replace('+', " "))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIGMA: &str = "https://www.figma.com/design/AbCdEf0123456789GhIjKl";
    const MAIL: &str = "https://mail.google.com/mail/u/0/";

    #[test]
    fn the_same_page_has_the_same_host_and_path() {
        for (link, address) in [
            ("https://example.com", "https://example.com/"),
            ("http://www.example.com/a/", "https://example.com/a"),
            ("https://Example.com:443/a%20b", "https://example.com/a%20b"),
            ("https://example.com/caf%C3%A9", "https://example.com/café"),
            ("http://localhost:3000/a", "http://localhost:3000/a"),
            // A place in the page is no other page.
            ("https://example.com/a#usage", "https://example.com/a#install"),
            ("https://example.com/a", "https://example.com/a#install"),
        ] {
            assert!(is_same_page(link, address), "{link} {address}");
            assert!(is_same_page(address, link), "{address} {link}");
        }
        for (link, address) in [
            ("https://example.com/a", "https://example.org/a"),
            ("https://mail.example.com/a", "https://example.com/a"),
            ("https://example.com/a", "https://example.com/A"),
            ("https://example.com/a", "https://example.com/a/b"),
            ("https://example.com", "https://example.com/a"),
            ("http://localhost:3000", "http://localhost:3001"),
            ("https://example.com", "about:blank"),
            ("https://example.com", ""),
            ("mailto:a@example.com", "mailto:a@example.com"),
            ("file:///a", "file:///a"),
        ] {
            assert!(!is_same_page(link, address), "{link} {address}");
        }
    }

    #[test]
    fn behind_an_id_a_path_may_go_on() {
        let titled = format!("{FIGMA}/Plan-for-May");
        assert!(is_same_page(FIGMA, &titled) && is_same_page(&titled, FIGMA));
        assert!(!is_same_page(&titled, &format!("{FIGMA}/Another")));
        for (short, long, is_same) in [
            // Without a digit.
            (
                "https://a.com/f/AbCdEfGhIjKlMnOpQrStUv",
                "https://a.com/f/AbCdEfGhIjKlMnOpQrStUv/x",
                true,
            ),
            (
                "https://a.com/Plan-0123456789abcdef0123",
                "https://a.com/Plan-0123456789abcdef0123/x",
                true,
            ),
            // Words, however long.
            (
                "https://a.com/docs/internationalization",
                "https://a.com/docs/internationalization/x",
                false,
            ),
            (
                "https://a.com/docs/gettingStartedWithForms",
                "https://a.com/docs/gettingStartedWithForms/x",
                false,
            ),
            (
                "https://a.com/10-things-to-do-in-spring-2026",
                "https://a.com/10-things-to-do-in-spring-2026/x",
                false,
            ),
        ] {
            assert_eq!(is_same_page(short, long), is_same, "{short}");
            assert_eq!(is_same_page(long, short), is_same, "{long}");
        }
    }

    #[test]
    fn what_the_link_asks_for_is_in_the_address_which_may_say_more() {
        let of = |rest: &str| format!("https://example.com/search{rest}");
        for (link, address, is_same) in [
            ("?q=red+cars", "?q=red%20cars&page=2", true),
            ("?b=2&a=1", "?a=1&b=2", true),
            ("", "?q=cars", true),
            ("?q=cars", "", false),
            ("?q=cars", "?q=boats", false),
            ("?q", "?q=", true),
            // They say where in it, or who sent somebody there.
            ("?q=cars&utm_source=x&utm_medium=y&t=42s&node-id=1-2", "?q=cars", true),
        ] {
            assert_eq!(is_same_page(&of(link), &of(address)), is_same, "{link} {address}");
        }
    }

    #[test]
    fn a_page_behind_the_hash_is_another_page() {
        for (link, address, is_same) in [
            ("https://a.com/#/users", "https://a.com/#/users", true),
            ("https://a.com/#/users", "https://a.com/#/bills", false),
            ("https://a.com/#/users", "https://a.com/", false),
            ("https://a.com/#!users", "https://a.com/#!bills", false),
            // The link leaves open which.
            ("https://a.com/", "https://a.com/#/users", true),
        ] {
            assert_eq!(is_same_page(link, address), is_same, "{link} {address}");
        }
        let mail = |rest: &str| format!("{MAIL}{rest}");
        for (link, address, is_same) in [
            ("#search/from%3Aana+bill", "#search/from%3Aana%20bill", true),
            ("#search/bill", "#search/ana", false),
            ("#search/bill", "#inbox", false),
            ("#sent", "#inbox", false),
            ("#inbox", "#inbox", true),
            ("#inbox", "#inbox/FMfcgzQXKWdLZQpVtWbR", false),
            ("", "#inbox", true),
        ] {
            assert_eq!(is_same_page(&mail(link), &mail(address)), is_same, "{link} {address}");
        }
    }

    #[test]
    fn a_link_to_a_site_leads_to_any_page_of_it() {
        let inbox = format!("{MAIL}#inbox");
        assert!(leads_to("https://mail.google.com", &inbox) && !is_same_page("https://mail.google.com", &inbox));
        assert!(leads_to("https://mail.google.com/?utm_source=x", &inbox));
        assert!(leads_to(&inbox, &inbox));
        for (link, address) in [
            // Each time it makes a new one.
            (
                "https://docs.new",
                "https://docs.google.com/document/d/0123456789abcdef0123/edit",
            ),
            ("https://meet.google.com/new", "https://meet.google.com/abc-defg-hij"),
            ("https://mail.google.com/#sent", &*inbox),
            ("https://mail.google.com", "https://accounts.google.com/"),
        ] {
            assert!(!leads_to(link, address), "{link} {address}");
        }
    }

    #[test]
    fn another_page_of_the_site_takes_the_place_of_one_and_another_document_does_not() {
        let mail = |rest: &str| format!("{MAIL}{rest}");
        let another = "https://www.figma.com/design/ZyXwVu9876543210TsRqPo";
        for (link, address, can) in [
            (&*mail("#search/ana"), &*mail("#search/bill"), true),
            ("https://mail.google.com", &mail("#search/bill"), true),
            (
                "https://www.google.com/search?q=a",
                "https://google.com/search?q=b",
                true,
            ),
            (another, FIGMA, false),
            ("https://www.figma.com/files/recent", FIGMA, false),
            (
                &mail("#inbox/FMfcgzQXKWdLZQpVtWbR"),
                &mail("#inbox/FMfcgzQXKWdLZQpVtWbS"),
                false,
            ),
            ("https://calendar.google.com", &mail("#inbox"), false),
            ("https://example.com", "about:blank", false),
        ] {
            assert_eq!(can_replace(link, address), can, "{link} {address}");
        }
    }

    #[test]
    fn a_browser_may_write_an_address_shorter() {
        for (address, written, is_so) in [
            (FIGMA, "figma.com/design/AbCdEf0123456789GhIjKl", true),
            (FIGMA, FIGMA, true),
            ("https://example.com/", "example.com", true),
            ("http://localhost:3000/a?b=c", "localhost:3000/a?b=c", true),
            ("https://example.com/caf%C3%A9", "example.com/café", true),
            ("https://example.com/a", "example.com", false),
            ("https://example.com/a", "example.com/a#usage", false),
            (
                "https://example.com/a",
                "example.org/?next=https://example.com/a",
                false,
            ),
            ("https://example.com", "river ba", false),
            ("https://example.com", "", false),
        ] {
            assert_eq!(is_written_so(address, written), is_so, "{address} {written}");
        }
        let bills = format!("{MAIL}#search/bill");
        assert!(is_written_so(&bills, "mail.google.com/mail/u/0/#search/bill"));
        assert!(!is_written_so(&bills, "mail.google.com/mail/u/0/#inbox"));
    }

    #[test]
    fn a_tab_may_have_the_page_by_its_name() {
        for (link, name, may) in [
            (
                "https://www.figma.com/design/AbC/Plan-for-May?node-id=1",
                "Plan for May – Figma",
                true,
            ),
            (
                "https://www.figma.com/design/AbC/Plan-for-May",
                "Plan for June – Figma",
                false,
            ),
            ("https://www.figma.com/design/AbC/Plan-for-May", "Plan for May", false),
            (
                "https://en.wikipedia.org/wiki/Caf%C3%A9_(drink)",
                "Cafe (drink) - Wikipedia",
                true,
            ),
            ("https://news.bbc.co.uk/sport", "Sport | BBC News", true),
            // Nothing says which page it is.
            ("https://www.figma.com", "Plan for May – Figma", false),
            ("https://www.figma.com/", "Figma", false),
            ("http://localhost:3000/plan", "Plan – localhost", false),
            ("mailto:plan@figma.com", "Plan – Figma", false),
        ] {
            assert_eq!(may_be_called(link, name), may, "{link} {name}");
        }
    }
}
