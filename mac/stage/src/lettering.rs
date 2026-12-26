//! All that is said of letters: their font, sizes, weights and spacing, over
//! the screen and in the windows. The font is Geist. Its files are in `fonts`
//! and part of the program: nobody installs it, and no other app sees it.

use std::cell::{OnceCell, RefCell};
use std::ptr;

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSFont, NSFontAttributeName, NSFontCascadeListAttribute, NSFontDescriptor, NSFontFeatureSelectorIdentifierKey,
    NSFontFeatureSettingsAttribute, NSFontFeatureTypeIdentifierKey, NSFontVariationAttribute, NSFontWeightMedium,
    NSFontWeightRegular, NSFontWeightSemibold, NSTrackingAttributeName,
};
use objc2_core_foundation::{CFData, CFDictionary, CFNumber, CFRange, CFRetained, CFString};
use objc2_core_text::{
    CTFont, CTFontManagerCreateFontDescriptorFromData, kCTFontWeightTrait, kCTLanguageAttributeName,
};
use objc2_foundation::{NSArray, NSDictionary, NSMutableAttributedString, NSNumber, NSRange, NSString, ns_string};

/// How letters of one size are set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letters {
    pub points: f64,
    /// From one line to the next.
    pub pitch: f64,
    /// Added between two of them, in points.
    pub tracking: f64,
}

/// What a page of a window is about, and what one writes in the box.
pub const TITLE: Letters = Letters {
    points: 22.0,
    pitch: 28.0,
    tracking: -0.55,
};
/// What is said and typed over the screen. There it is what a title is in a
/// window: no place has more than three sizes.
pub const LARGE: Letters = Letters {
    points: 17.0,
    pitch: 24.0,
    tracking: -0.29,
};
/// The title of an answer.
pub const HEADING: Letters = Letters {
    tracking: -0.34,
    ..LARGE
};
pub const BODY: Letters = Letters {
    points: 14.0,
    pitch: 21.0,
    tracking: -0.08,
};
pub const SMALL: Letters = Letters {
    points: 12.0,
    pitch: 16.0,
    tracking: 0.0,
};
/// Of a sum that they are asked for: it has its line for itself, and nothing over it. Any tighter,
/// and the 6 and the 7 in it touch.
pub const SUM: Letters = Letters {
    points: 44.0,
    pitch: 48.0,
    tracking: -1.1,
};
/// The same when it is a long one.
pub const LONG_SUM: Letters = Letters {
    points: 30.0,
    pitch: 36.0,
    tracking: -0.75,
};
/// Lines of code are read one by one.
pub const CODE: Letters = Letters { pitch: 18.0, ..SMALL };

impl Letters {
    /// How high the capitals are.
    pub fn capitals(self) -> f64 {
        0.71 * self.points
    }

    /// What letters stand on, from the top of their line: its middle is that
    /// of the capitals.
    pub fn base(self) -> f64 {
        (self.pitch + self.capitals()) / 2.0
    }
}

/// How strong letters are, as their font counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    /// To read.
    Regular = 400,
    /// To press.
    Medium = 500,
    /// Of titles, and what stands out in a text.
    Strong = 600,
}

/// A file of the font.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cut {
    Upright,
    Italic,
    Mono,
}

const FILES: [&[u8]; 3] = [
    include_bytes!("../fonts/Geist.ttf"),
    include_bytes!("../fonts/Geist-Italic.ttf"),
    include_bytes!("../fonts/GeistMono.ttf"),
];

/// The signs of keys. Our font has only some of them, and in "⇧⌘S" they would
/// be of two kinds. In that of the system they are as high as our capitals.
const KEYS: &str = "⌃⌥⇧⌘⏎↩⌤⇥⌫⌦⎋⇪";

/// Our font has five letters of Greek, and its small omega is a capital: in
/// "ακύρωση" there would be a letter of another word.
fn is_greek(sign: char) -> bool {
    matches!(sign, '\u{370}'..='\u{3ff}' | '\u{1f00}'..='\u{1fff}')
}

/// The font that the system takes for these beside ours is laid out wrongly in a
/// window: a part of the letter in "ಪ್ರೋಗ್ರಾಂ" stands where the line begins.
fn is_kannada(sign: char) -> bool {
    matches!(sign, '\u{c80}'..='\u{cff}')
}

/// An accent that is a sign of its own, as in the names of files, and what joins
/// letters or keeps them apart.
fn goes_along(sign: char) -> bool {
    matches!(sign, '\u{300}'..='\u{36f}' | '\u{200c}' | '\u{200d}')
}

/// What tells one font from the others.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Kind {
    cut: Cut,
    points: f64,
    weight: Weight,
    has_even_digits: bool,
}

thread_local! {
    /// What is in each file. It takes a while to read one.
    static CUTS: [OnceCell<Retained<NSFontDescriptor>>; 3] = const { [const { OnceCell::new() }; 3] };
    /// All that were asked for. The system measures the letters of each one
    /// again.
    static MADE: RefCell<Vec<(Kind, Retained<NSFont>)>> = const { RefCell::new(Vec::new()) };
}

pub fn font(letters: Letters, weight: Weight, is_italic: bool) -> Retained<NSFont> {
    Kind {
        cut: if is_italic { Cut::Italic } else { Cut::Upright },
        points: letters.points,
        weight,
        has_even_digits: false,
    }
    .font()
}

/// For numbers that change, or that stand under each other: all digits are as
/// wide.
pub fn even_digits(letters: Letters, weight: Weight) -> Retained<NSFont> {
    Kind {
        cut: Cut::Upright,
        points: letters.points,
        weight,
        has_even_digits: true,
    }
    .font()
}

/// Of keys, code and the names of files: every sign is as wide.
pub fn code() -> Retained<NSFont> {
    Kind {
        cut: Cut::Mono,
        points: CODE.points,
        weight: Weight::Medium,
        has_even_digits: false,
    }
    .font()
}

impl Kind {
    fn font(self) -> Retained<NSFont> {
        let known = MADE.with_borrow(|made| {
            made.iter()
                .find(|(kind, _)| *kind == self)
                .map(|(_, font)| font.clone())
        });
        known.unwrap_or_else(|| {
            let font = self.made();
            MADE.with_borrow_mut(|made| made.push((self, font.clone())));
            font
        })
    }

    fn made(self) -> Retained<NSFont> {
        let axis = NSNumber::new_u32(u32::from_be_bytes(*b"wght"));
        let weight = NSNumber::new_f64(f64::from(self.weight as u16));
        let axes = NSDictionary::from_retained_objects(&[&*axis], &[weight]);
        let cut = self.cut as usize;
        let cut = CUTS.with(|cuts| cuts[cut].get_or_init(|| read(FILES[cut])).clone());
        // SAFETY: the values are what these attributes take: an axis with its
        // place, a list of fonts, and a list of choices.
        let look = unsafe {
            let names = [
                NSFontVariationAttribute,
                NSFontCascadeListAttribute,
                NSFontFeatureSettingsAttribute,
            ];
            let (system, features) = (self.system(), self.features());
            let looks: [&AnyObject; 3] = [axes.as_ref(), system.as_ref(), features.as_ref()];
            cut.fontDescriptorByAddingAttributes(&NSDictionary::from_slices(&names, &looks))
        };
        NSFont::fontWithDescriptor_size(&look, self.points).expect("a test makes them all")
    }

    /// Other alphabets come from the font of the system.
    fn system(self) -> Retained<NSArray<NSFontDescriptor>> {
        // SAFETY: constants of AppKit.
        let weight = unsafe {
            match self.weight {
                Weight::Regular => NSFontWeightRegular,
                Weight::Medium => NSFontWeightMedium,
                Weight::Strong => NSFontWeightSemibold,
            }
        };
        NSArray::from_retained_slice(&[NSFont::systemFontOfSize_weight(self.points, weight).fontDescriptor()])
    }

    /// The choices of the font that are not its usual ones.
    fn features(self) -> Retained<NSArray<NSDictionary<NSString, NSNumber>>> {
        let choices: &[[i32; 2]] = match self {
            // No sign that stands for two or three, as an arrow would for "->",
            // and none that looks at the ones beside it.
            Kind { cut: Cut::Mono, .. } => &[[1, 3], [36, 1]],
            // How digits are spaced: all the same.
            Kind {
                has_even_digits: true, ..
            } => &[[6, 0]],
            _ => &[],
        };
        // SAFETY: constants of AppKit.
        let names = unsafe { [NSFontFeatureTypeIdentifierKey, NSFontFeatureSelectorIdentifierKey] };
        let choice = |choice: &[i32; 2]| NSDictionary::from_retained_objects(&names, &choice.map(NSNumber::new_i32));
        NSArray::from_retained_slice(&choices.iter().map(choice).collect::<Vec<_>>())
    }
}

fn read(file: &'static [u8]) -> Retained<NSFontDescriptor> {
    let file = CFData::from_static_bytes(file);
    // SAFETY: the data is a font, and what comes of it is one of AppKit too.
    unsafe {
        let look = CTFontManagerCreateFontDescriptorFromData(&file).expect("a test reads them all");
        Retained::cast_unchecked(Retained::from(look))
    }
}

/// A font of AppKit is one of Core Text.
fn of_core_text(font: &NSFont) -> &CTFont {
    // SAFETY: it is, and the other way round.
    unsafe { &*ptr::from_ref(font).cast::<CTFont>() }
}

/// What the system takes in place of that font for a letter that is not in it: as
/// large, and as strong.
fn in_place_of(font: &NSFont, letter: &'static str) -> Retained<NSFont> {
    let first = CFRange { location: 0, length: 1 };
    // SAFETY: the place is inside of the text, and a font of Core Text is one of
    // AppKit.
    unsafe {
        let font = of_core_text(font).for_string(&CFString::from_static_str(letter), first);
        Retained::cast_unchecked(Retained::from(font))
    }
}

/// Letters that are not in our font, and what they are written in beside it.
type Other = (fn(char) -> bool, fn(&NSFont) -> Retained<NSFont>);
const OTHERS: [Other; 2] = [(is_greek, for_greek), (is_kannada, for_kannada)];

fn for_greek(font: &NSFont) -> Retained<NSFont> {
    in_place_of(font, "ά")
}

fn for_kannada(font: &NSFont) -> Retained<NSFont> {
    // SAFETY: the traits of a font have names, and this one is a number.
    let weight = unsafe {
        let traits = CFRetained::cast_unchecked::<CFDictionary<CFString, CFNumber>>(of_core_text(font).traits());
        traits.get(kCTFontWeightTrait).and_then(|weight| weight.as_f64())
    };
    let system = NSFont::systemFontOfSize_weight(font.pointSize(), weight.unwrap_or_default());
    in_place_of(&system, "ಕ")
}

/// Where such signs are, as `NSString` counts them. Those beside each other are
/// one place, and what goes along with a letter stays with it.
fn places(words: &str, is_one: impl Fn(char) -> bool) -> Vec<NSRange> {
    let mut places: Vec<NSRange> = Vec::new();
    let mut at = 0;
    for sign in words.chars() {
        let long = sign.len_utf16();
        match places.last_mut().filter(|last| last.end() == at) {
            Some(last) if is_one(sign) || goes_along(sign) => last.length += long,
            _ if is_one(sign) => places.push(NSRange::new(at, long)),
            _ => {}
        }
        at += long;
    }
    places
}

/// Whether ” opens in it, as in Swedish, or “ closes, as in German.
fn turns_its_quotes(words: &str) -> bool {
    let signs: Vec<char> = words.chars().collect();
    let is_quote = |at: usize| {
        let before = at.checked_sub(1).map_or(' ', |before| signs[before]);
        let is_a_letter_next = signs.get(at + 1).is_some_and(|sign| sign.is_alphanumeric());
        match signs[at] {
            '”' => (before.is_whitespace() || before == '(') && is_a_letter_next,
            '“' => !before.is_whitespace() && !is_a_letter_next,
            _ => false,
        }
    };
    (0..signs.len()).any(is_quote)
}

/// A text in that font, and as close as these letters are.
pub fn written(words: &str, letters: Letters, font: &NSFont) -> Retained<NSMutableAttributedString> {
    let set = NSMutableAttributedString::initWithString(NSMutableAttributedString::alloc(), &NSString::from_str(words));
    let all = NSRange::new(0, set.length());
    // SAFETY: the values are of the kinds that these attributes take, and all
    // places are inside of the text.
    unsafe {
        set.addAttribute_value_range(NSFontAttributeName, font, all);
        set.addAttribute_value_range(NSTrackingAttributeName, &NSNumber::new_f64(letters.tracking), all);
        for keys in places(words, |sign| KEYS.contains(sign)) {
            let system = NSFont::systemFontOfSize_weight(letters.points, NSFontWeightMedium);
            set.addAttribute_value_range(NSFontAttributeName, &system, keys);
        }
        // The system breaks a line after each ” and before each “, unless it is told that the text is in
        // one of these languages.
        if turns_its_quotes(words) {
            let name = &*ptr::from_ref(kCTLanguageAttributeName).cast::<NSString>();
            set.addAttribute_value_range(name, ns_string!("sv"), all);
        }
        for (is_one, other) in OTHERS {
            let places = places(words, is_one);
            if places.is_empty() {
                continue;
            }
            let other = other(font);
            for word in places {
                set.addAttribute_value_range(NSFontAttributeName, &other, word);
            }
        }
    }
    set
}

#[cfg(test)]
mod tests {
    use objc2_app_kit::NSAttributedStringNSStringDrawing;

    use super::*;

    const SIZES: [Letters; 7] = [TITLE, LARGE, BODY, SMALL, CODE, SUM, LONG_SUM];

    fn width(text: &str, font: &NSFont) -> f64 {
        written(text, SMALL, font).size().width
    }

    #[test]
    fn every_letter_comes_from_our_own_files() {
        for letters in SIZES {
            for (is_italic, name) in [(false, "Geist"), (true, "Geist")] {
                let fonts =
                    [Weight::Regular, Weight::Medium, Weight::Strong].map(|weight| font(letters, weight, is_italic));
                for font in &fonts {
                    assert_eq!(font.pointSize(), letters.points);
                    let family = font.familyName().map(|name| name.to_string());
                    assert_eq!(family.as_deref(), Some(name), "{}", font.fontName());
                }
                let [regular, medium, strong] = fonts.each_ref().map(|font| width("Nothing is sent", font));
                assert!(regular < medium && medium < strong, "{regular} {medium} {strong}");
            }
        }
        assert_eq!(code().familyName().unwrap().to_string(), "Geist Mono");
        for signs in ["il1.", "...a", "->!=", "--=="] {
            assert_eq!(width(signs, &code()), width("MW0@", &code()), "{signs}: none is joined");
        }
    }

    #[test]
    fn capitals_are_in_the_middle_of_their_line() {
        for letters in SIZES {
            let font = font(letters, Weight::Regular, false);
            let near = |a: f64, b: f64| assert!((a - b).abs() < 0.01, "{letters:?}: {a} {b}");
            near(letters.capitals(), font.capHeight());
            near(font.ascender() + font.descender(), font.capHeight());
            near(letters.base() - letters.capitals() / 2.0, letters.pitch / 2.0);
        }
    }

    #[test]
    fn signs_of_a_kind_are_found_where_they_stand() {
        let all = |words: &str, is_one: fn(char) -> bool| -> Vec<(usize, usize)> {
            let places = places(words, is_one);
            places.iter().map(|place| (place.location, place.length)).collect()
        };
        let found = |words: &str| all(words, is_greek);
        assert_eq!(found("Nothing"), []);
        assert_eq!(found("ακύρωση"), [(0, 7)]);
        // An emoji is two for the system.
        assert_eq!(found("🙂 ναι, το"), [(3, 3), (8, 2)]);
        assert_eq!(
            found("e\u{301} ακυ\u{301}ρωση."),
            [(3, 8)],
            "an accent stays with its letter"
        );
        let kannada = "👩\u{200d}👧 ಆ್ಯಪ್\u{200c}ಗಳು, ಈಗ";
        assert_eq!(
            all(kannada, is_kannada),
            [(6, 9), (17, 2)],
            "what keeps letters apart, too"
        );
    }

    #[test]
    fn kannada_is_as_large_and_as_strong_as_ours() {
        for weight in [Weight::Regular, Weight::Medium, Weight::Strong] {
            let ours = font(BODY, weight, false);
            let text = written("Dardo ಬಳಸಿ", BODY, &ours);
            // SAFETY: the place is inside of the text, and nobody wants the range.
            let its = unsafe { text.attribute_atIndex_effectiveRange(NSFontAttributeName, 6, ptr::null_mut()) };
            let its = its.unwrap().downcast::<NSFont>().unwrap();
            assert_eq!((its.pointSize(), &its), (BODY.points, &for_kannada(&ours)));
            assert!(its != for_kannada(&font(TITLE, weight, false)));
        }
        let wide = |weight| width("ಬಳಸಿ", &font(BODY, weight, false));
        assert!(wide(Weight::Regular) < wide(Weight::Medium) && wide(Weight::Medium) < wide(Weight::Strong));
    }

    #[test]
    fn quotes_are_turned_where_the_sign_that_closes_opens() {
        for turned in [
            "Säg ”öppna Anteckningar”",
            "”open Notes“ کہیں",
            "(”open Notes”)",
            "Sag „öffne Notizen“.",
        ] {
            assert!(turns_its_quotes(turned), "{turned}");
        }
        for usual in [
            "Say “open Notes”, or (“press Save”)",
            "“메모 열어 줘”라고",
            "说“打开备忘录”",
            "«open Notes»",
            "14” wide",
            "",
        ] {
            assert!(!turns_its_quotes(usual), "{usual}");
        }
    }

    #[test]
    fn a_number_that_changes_stays_as_wide() {
        for letters in SIZES {
            let usual = font(letters, Weight::Regular, false);
            let even = even_digits(letters, Weight::Regular);
            let jumps = |font: &NSFont| (width("11:11", font) - width("20:48", font)).abs();
            assert!(
                jumps(&usual) > 0.1 * letters.points && jumps(&even) < 0.5,
                "{letters:?}"
            );
        }
    }
}
