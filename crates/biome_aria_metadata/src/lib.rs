use std::str::FromStr;

include!(concat!(env!("OUT_DIR"), "/roles_and_attributes.rs"));

pub const ISO_COUNTRIES: [&str; 233] = [
    "AF", "AL", "DZ", "AS", "AD", "AO", "AI", "AQ", "AG", "AR", "AM", "AW", "AU", "AT", "AZ", "BS",
    "BH", "BD", "BB", "BY", "BE", "BZ", "BJ", "BM", "BT", "BO", "BA", "BW", "BR", "IO", "VG", "BN",
    "BG", "BF", "MM", "BI", "KH", "CM", "CA", "CV", "KY", "CF", "TD", "CL", "CN", "CX", "CC", "CO",
    "KM", "CK", "CR", "HR", "CU", "CY", "CZ", "CD", "DK", "DJ", "DM", "DO", "EC", "EG", "SV", "GQ",
    "ER", "EE", "ET", "FK", "FO", "FJ", "FI", "FR", "PF", "GA", "GM", "GE", "DE", "GH", "GI", "GR",
    "GL", "GD", "GU", "GT", "GN", "GW", "GY", "HT", "VA", "HN", "HK", "HU", "IS", "IN", "ID", "IR",
    "IQ", "IE", "IM", "IL", "IT", "CI", "JM", "JP", "JE", "JO", "KZ", "KE", "KI", "KW", "KG", "LA",
    "LV", "LB", "LS", "LR", "LY", "LI", "LT", "LU", "MO", "MK", "MG", "MW", "MY", "MV", "ML", "MT",
    "MH", "MR", "MU", "YT", "MX", "FM", "MD", "MC", "MN", "ME", "MS", "MA", "MZ", "NA", "NR", "NP",
    "NL", "AN", "NC", "NZ", "NI", "NE", "NG", "NU", "KP", "MP", "NO", "OM", "PK", "PW", "PA", "PG",
    "PY", "PE", "PH", "PN", "PL", "PT", "PR", "QA", "CG", "RO", "RU", "RW", "BL", "SH", "KN", "LC",
    "MF", "PM", "VC", "WS", "SM", "ST", "SA", "SN", "RS", "SC", "SL", "SG", "SK", "SI", "SB", "SO",
    "ZA", "KR", "ES", "LK", "SD", "SR", "SJ", "SZ", "SE", "CH", "SY", "TW", "TJ", "TZ", "TH", "TL",
    "TG", "TK", "TO", "TT", "TN", "TR", "TM", "TC", "TV", "UG", "UA", "AE", "GB", "US", "UY", "VI",
    "UZ", "VU", "VE", "VN", "WF", "EH", "YE", "ZM", "ZW",
];

pub const ISO_LANGUAGES: [&str; 150] = [
    "ab", "aa", "af", "sq", "am", "ar", "an", "hy", "as", "ay", "az", "ba", "eu", "bn", "dz", "bh",
    "bi", "br", "bg", "my", "be", "km", "ca", "zh", "co", "hr", "cs", "da", "nl", "en", "eo", "et",
    "fo", "fa", "fj", "fi", "fr", "fy", "gl", "gd", "gv", "ka", "de", "el", "kl", "gn", "gu", "ht",
    "ha", "he", "iw", "hi", "hu", "is", "io", "id", "in", "ia", "ie", "iu", "ik", "ga", "it", "ja",
    "jv", "kn", "ks", "kk", "rw", "ky", "rn", "ko", "ku", "lo", "la", "lv", "li", "ln", "lt", "mk",
    "mg", "ms", "ml", "mt", "mi", "mr", "mo", "mn", "na", "ne", "no", "nb", "nn", "oc", "or", "om",
    "ps", "pl", "pt", "pa", "qu", "rm", "ro", "ru", "sm", "sg", "sa", "sr", "sh", "st", "tn", "sn",
    "ii", "sd", "si", "ss", "sk", "sl", "so", "es", "su", "sw", "sv", "tl", "tg", "ta", "tt", "te",
    "th", "bo", "ti", "to", "ts", "tr", "tk", "tw", "ug", "uk", "ur", "uz", "vi", "vo", "wa", "cy",
    "wo", "xh", "yi", "ji", "yo", "zu",
];

pub const ISO_SCRIPTS: [&str; 28] = [
    "Arab", "Armn", "Beng", "Cyrl", "Deva", "Ethi", "Grek", "Gujr", "Guru", "Hang", "Hani", "Hans",
    "Hant", "Hebr", "Hira", "Kana", "Khmr", "Laoo", "Latn", "Mlym", "Mymr", "Orya", "Sinh", "Taml",
    "Telu", "Thai", "Tibt", "Zyyy",
];

/// Returns whether the given string is a valid ISO country code
pub fn is_valid_country(country: &str) -> bool {
    IsoCountries::from_str(country).is_ok()
}

/// Returns whether the given string is a valid ISO language code
pub fn is_valid_language(language: &str) -> bool {
    IsoLanguages::from_str(language).is_ok()
}

/// Returns whether the given string is a valid ISO script code
pub fn is_valid_script(script: &str) -> bool {
    IsoScripts::from_str(script).is_ok()
}

/// An array of all available countries
pub fn countries() -> &'static [&'static str] {
    &ISO_COUNTRIES
}

/// An array of all available languages
pub fn languages() -> &'static [&'static str] {
    &ISO_LANGUAGES
}

/// An array of all available scripts
pub fn scripts() -> &'static [&'static str] {
    &ISO_SCRIPTS
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AriaAttributeKind {
    Property,
    State,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AriaValueType {
    /// `false`/`true`
    Boolean,
    IdReference,
    IdReferenceList,
    Integer,
    Number,
    /// `undefined`/`false`/`true`
    OptionalBoolean,
    /// Non-empty string
    String,
    /// A token among the given slice of tokens
    Token(&'static [&'static str]),
    /// A list of tokens among the given slice of tokens
    TokenList(&'static [&'static str]),
    /// `false`/`true`/`mixed`
    Tristate,
}
impl AriaValueType {
    /// It checks if `value` is valid for the `self` type.
    ///
    /// [Source](https://www.w3.org/TR/wai-aria-1.2/#propcharacteristic_value)
    ///
    /// ## Examples
    ///
    /// ```
    /// use biome_aria_metadata::AriaAttribute;
    ///
    /// assert!(AriaAttribute::AriaCurrent.value_type().contains("true"));
    /// assert!(AriaAttribute::AriaCurrent.value_type().contains("step"));
    ///
    /// assert!(!AriaAttribute::AriaCurrent.value_type().contains("something_not_allowed"));
    /// ```
    pub fn contains(&self, value: &str) -> bool {
        if value.is_empty() {
            return false;
        }
        match self {
            Self::String => true,
            Self::IdReference => is_valid_html_id(value),
            Self::IdReferenceList => value.split_ascii_whitespace().all(is_valid_html_id),
            Self::Integer => value.parse::<u32>().is_ok(),
            Self::Number => value.parse::<f32>().is_ok(),
            Self::Boolean => matches!(value, "false" | "true"),
            Self::OptionalBoolean => matches!(value, "undefined" | "false" | "true"),
            Self::Token(tokens) => tokens.contains(&value),
            Self::TokenList(tokens) => value.split_ascii_whitespace().all(|input_token| {
                tokens
                    .iter()
                    .any(|allowed_token| allowed_token.trim() == input_token)
            }),
            Self::Tristate => matches!(value, "false" | "true" | "mixed"),
        }
    }
}

impl AriaAttribute {
    /// The most edits that [Self::closest_to] accepts between a name and an attribute.
    const MAX_SUGGESTION_EDITS: usize = 2;

    /// Returns the ARIA attribute that `name` most likely misspells.
    ///
    /// A name that is an attribute with a different ASCII case returns this attribute.
    /// Otherwise, `name` is compared without ASCII case to every attribute. An edit inserts,
    /// removes or replaces a character, or swaps two adjacent characters. The attribute with
    /// the fewest edits is returned when:
    /// - it is not deprecated;
    /// - it needs at most one edit for every three characters after `aria-` in `name`, and
    ///   two edits at most;
    /// - every other attribute needs at least two edits more, so the choice is clear.
    ///
    /// ## Examples
    ///
    /// ```
    /// use biome_aria_metadata::AriaAttribute;
    ///
    /// assert_eq!(AriaAttribute::closest_to("aria-labeledby"), Some(AriaAttribute::AriaLabelledby));
    /// assert_eq!(AriaAttribute::closest_to("aria-Hidden"), Some(AriaAttribute::AriaHidden));
    ///
    /// assert_eq!(AriaAttribute::closest_to("aria-lorem"), None);
    /// // Two edits from `aria-label` and three from `aria-labelledby`: not clear.
    /// assert_eq!(AriaAttribute::closest_to("aria-labelby"), None);
    /// ```
    pub fn closest_to(name: &str) -> Option<Self> {
        if let Some(&attribute) = Self::ALL
            .iter()
            .find(|attribute| attribute.as_str().eq_ignore_ascii_case(name))
        {
            return Some(attribute);
        }
        let suffix_length = name
            .get("aria-".len()..)
            .map_or(0, |suffix| suffix.chars().count());
        let max_edits = (suffix_length / 3).min(Self::MAX_SUGGESTION_EDITS);
        // The closest attribute and its edits, and the edits of the next closest one.
        let mut closest: Option<(Self, usize)> = None;
        let mut next_closest_edits = usize::MAX;
        for &attribute in Self::ALL {
            let edits = edit_distance(name, attribute.as_str());
            match closest {
                Some((_, closest_edits)) if edits >= closest_edits => {
                    next_closest_edits = next_closest_edits.min(edits);
                }
                _ => {
                    if let Some((_, closest_edits)) = closest {
                        next_closest_edits = next_closest_edits.min(closest_edits);
                    }
                    closest = Some((attribute, edits));
                }
            }
        }
        let (attribute, edits) = closest?;
        (!attribute.is_deprecated() && edits <= max_edits && next_closest_edits >= edits + 2)
            .then_some(attribute)
    }
}

/// Returns the fewest edits that change `a` into `b`, ignoring ASCII case.
///
/// An edit inserts, removes or replaces a character, or swaps two adjacent characters.
/// A character is not edited again after a swap (the optimal string alignment distance).
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().map(|c| c.to_ascii_lowercase()).collect();
    let b: Vec<char> = b.chars().map(|c| c.to_ascii_lowercase()).collect();
    // `before_previous`, `previous` and `current` are the rows of the distance matrix for
    // the prefixes of `a` with `i - 2`, `i - 1` and `i` characters.
    let mut before_previous = vec![0; b.len() + 1];
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        current[0] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            current[j] = (previous[j] + 1)
                .min(current[j - 1] + 1)
                .min(previous[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                current[j] = current[j].min(before_previous[j - 2] + 1);
            }
        }
        std::mem::swap(&mut before_previous, &mut previous);
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

/// Is `id` a valid HTML identifier?
///
/// Browsers allows arbitrary sequence of characters for identifiers.
/// However, it is commonly accepted that an identifier should not contain
/// characters recognized as whitespaces by HTML.
/// Whitespaces are used to separate two identifier in a list of identifiers.
///
/// See https://developer.mozilla.org/en-US/docs/Web/HTML/Global_attributes/id#syntax
fn is_valid_html_id(id: &str) -> bool {
    !id.is_empty() && !id.bytes().any(|b| b.is_ascii_whitespace())
}

impl AriaRole {
    /// Returns the first valid role from `roles`, a space-separated list of roles.
    ///
    /// If a role attribute has multiple values, the first valid role (specified role) will be used.
    /// See <https://www.w3.org/TR/2014/REC-wai-aria-implementation-20140320/#mapping_role>
    ///
    /// ```
    /// use biome_aria_metadata::AriaRole;
    /// assert_eq!(AriaRole::from_roles("INVALID main FALLBACK"), Some(AriaRole::Main));
    /// ```
    pub fn from_roles(roles: &str) -> Option<Self> {
        roles
            .split_ascii_whitespace()
            .find_map(|value| value.parse().ok())
    }

    /// Returns `true` if the given role inherits of `AriaAbstractRole::Widget` and is not `Self::Progressbar`.
    ///
    /// This corresponds to a role that defines a user interface widget (slider, tree control, ...)
    pub fn is_interactive(self) -> bool {
        // `progressbar` inherits of `widget`, but its value is always `readonly`.
        // So we treat it as a non-interactive role.
        self != Self::Progressbar
            && self
                .inherited_abstract_roles()
                .contains(&AriaAbstractRole::Widget)
    }

    /// Returns `true` if the given role is not interactive and is not `Self::Toolbar`.
    pub fn is_non_interactive(self) -> bool {
        // FIXME: could we make `Self""is_non_interactive` the negation of `Self""is_interactive`?
        //
        // This current asymmetry is ported from  ESLint JSX A11y:
        // https://github.com/jsx-eslint/eslint-plugin-jsx-a11y/blob/main/src/util/isNonInteractiveElement.js#L30
        // We should assess if this asymmetry is intended.
        //
        // `toolbar` doesn't inherit of `widget`, but it does support  `aria-activedescendant`.
        // So, we treat it as a interactive role.
        self != Self::Toolbar && !self.is_interactive()
    }

    /// Returns `true` if the given role inherits of `AriaAbstractRole::Structure`.
    ///
    /// This corresponds to a role that defines the page structure (section, navigation, ...).
    pub fn is_presentational(self) -> bool {
        self.inherited_abstract_roles()
            .contains(&AriaAbstractRole::Structure)
    }

    /// Returns `true` if the given role inherits of `AriaAbstractRole::Composite`.
    pub fn is_composite(self) -> bool {
        self.inherited_abstract_roles()
            .contains(&AriaAbstractRole::Composite)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AriaAttributes(&'static [AriaAttribute]);
impl AriaAttributes {
    // Same as `Self::default`, but usable in `const` context.
    pub const fn empty() -> Self {
        Self(&[])
    }

    pub fn contains(self, value: &AriaAttribute) -> bool {
        self.0.contains(value)
    }

    pub fn iter(self) -> impl Iterator<Item = AriaAttribute> {
        self.0.iter().copied()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AriaAbstractRoles(&'static [AriaAbstractRole]);
impl AriaAbstractRoles {
    // Same as `Self::default`, but usable in `const` context.
    pub const fn empty() -> Self {
        Self(&[])
    }

    pub fn contains(self, value: &AriaAbstractRole) -> bool {
        self.0.contains(value)
    }

    pub fn iter(self) -> impl Iterator<Item = AriaAbstractRole> {
        self.0.iter().copied()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AriaRoles(&'static [AriaRole]);
impl AriaRoles {
    // Same as `Self::default`, but usable in `const` context.
    pub const fn empty() -> Self {
        Self(&[])
    }

    pub fn contains(self, value: &AriaRole) -> bool {
        self.0.contains(value)
    }

    pub fn iter(self) -> impl Iterator<Item = AriaRole> {
        self.0.iter().copied()
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct HtmlElementInstance {
    pub element: HtmlElement,
    pub attributes: &'static [HtmlAttributeInstance],
}
impl std::fmt::Display for HtmlElementInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<{}", self.element)?;
        for attribute in self.attributes {
            write!(f, " {attribute}")?;
        }
        write!(f, ">")
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct HtmlAttributeInstance {
    pub attribute: HtmlAttribute,
    pub value: &'static str,
}
impl std::fmt::Display for HtmlAttributeInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}=\"{}\"", self.attribute, self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::{AriaAttribute, edit_distance};

    #[test]
    fn edit_distance_counts_each_kind_of_edit() {
        assert_eq!(edit_distance("aria-label", "aria-label"), 0);
        assert_eq!(edit_distance("aria-labl", "aria-label"), 1);
        assert_eq!(edit_distance("aria-labell", "aria-label"), 1);
        assert_eq!(edit_distance("aria-labek", "aria-label"), 1);
        assert_eq!(edit_distance("aria-lable", "aria-label"), 1);
        assert_eq!(edit_distance("", "aria"), 4);
        assert_eq!(edit_distance("ca", "abc"), 3);
        assert_eq!(edit_distance("ARIA-Labl", "aria-label"), 1);
    }

    #[test]
    fn closest_to_returns_every_attribute_for_its_own_name() {
        for &attribute in AriaAttribute::ALL {
            assert_eq!(
                AriaAttribute::closest_to(attribute.as_str()),
                Some(attribute)
            );
            assert_eq!(
                AriaAttribute::closest_to(&attribute.as_str().to_ascii_uppercase()),
                Some(attribute)
            );
        }
    }

    #[test]
    fn closest_to_suggests_an_attribute_two_edits_away_at_most() {
        assert_eq!(
            AriaAttribute::closest_to("aria-labeledby"),
            Some(AriaAttribute::AriaLabelledby)
        );
        assert_eq!(
            AriaAttribute::closest_to("aria-describeby"),
            Some(AriaAttribute::AriaDescribedby)
        );
        assert_eq!(
            AriaAttribute::closest_to("aria-expand"),
            Some(AriaAttribute::AriaExpanded)
        );
        assert_eq!(
            AriaAttribute::closest_to("aria-lable"),
            Some(AriaAttribute::AriaLabel)
        );
        assert_eq!(AriaAttribute::closest_to("aria-hid"), None);
        assert_eq!(AriaAttribute::closest_to("aria-lorem"), None);
    }

    #[test]
    fn closest_to_allows_fewer_edits_in_a_short_name() {
        // One edit for every three characters after `aria-`.
        assert_eq!(
            AriaAttribute::closest_to("aria-lable"),
            Some(AriaAttribute::AriaLabel)
        );
        assert_eq!(AriaAttribute::closest_to("aria-size"), None);
        assert_eq!(AriaAttribute::closest_to("aria-link"), None);
        assert_eq!(AriaAttribute::closest_to("aria-set"), None);
        assert_eq!(AriaAttribute::closest_to("aria-"), None);
    }

    #[test]
    fn closest_to_does_not_suggest_when_another_attribute_is_one_edit_further() {
        // Two edits from `aria-label`, three from `aria-labelledby`.
        assert_eq!(AriaAttribute::closest_to("aria-labelby"), None);
        assert_eq!(AriaAttribute::closest_to("aria-labeled"), None);
        // One edit from `aria-label`, three from `aria-level`.
        assert_eq!(
            AriaAttribute::closest_to("aria-labell"),
            Some(AriaAttribute::AriaLabel)
        );
    }

    #[test]
    fn closest_to_does_not_suggest_when_two_attributes_are_as_close() {
        // One edit from both `aria-colspan` and `aria-rowspan`.
        assert_eq!(AriaAttribute::closest_to("aria-cowspan"), None);
    }

    #[test]
    fn closest_to_does_not_suggest_a_deprecated_attribute() {
        assert!(AriaAttribute::AriaGrabbed.is_deprecated());
        assert_eq!(AriaAttribute::closest_to("aria-grabed"), None);
        assert_eq!(
            AriaAttribute::closest_to("aria-Grabbed"),
            Some(AriaAttribute::AriaGrabbed)
        );
    }
}
