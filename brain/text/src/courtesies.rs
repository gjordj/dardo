//! What people say around a request, a yes or a no, in English and in Spanish: "oye,
//! …", "…, porfa". It asks for nothing. All in small letters and without accents.

/// At both ends.
pub const COURTESIES: [&str; 3] = ["please", "por favor", "porfa"];
/// What is heard of a cough, a breath or a hum, at both ends too. Nobody knows which of
/// them it was, so alone it is no answer.
pub const MURMURS: [&str; 4] = ["uh-huh", "mhm", "mm-hmm", "aja"];
/// Before it. "Sí, bueno" is not all of it yet.
pub const OPENINGS: [&str; 9] = ["hey", "well", "oh", "ah", "oye", "bueno", "a ver", "ay", "uy"];
/// They look for the next word.
pub const HESITATIONS: [&str; 11] = ["eh", "ehm", "em", "er", "erm", "hmm", "mm", "mmm", "uh", "uhm", "um"];
