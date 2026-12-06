//! Rebrand table from `spec/rebrand.json`.
//!
//! The patterns are a small regex subset: literals, `\b` word boundaries and
//! backslash-escaped characters (`\.`). Anything else is treated literally, so
//! a pattern the loader cannot parse degrades to a plain substring match.
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Lit(char),
    Boundary,
}

#[derive(Debug, Clone)]
pub struct Rule {
    tokens: Vec<Token>,
    replace: String,
}

impl Rule {
    pub fn compile(pattern: &str, replace: &str) -> Self {
        let mut tokens = Vec::new();
        let mut chars = pattern.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '\\' => match chars.next() {
                    Some('b') => tokens.push(Token::Boundary),
                    Some(other) => tokens.push(Token::Lit(other)),
                    None => tokens.push(Token::Lit('\\')),
                },
                _ => tokens.push(Token::Lit(ch)),
            }
        }
        Self {
            tokens,
            replace: replace.to_string(),
        }
    }

    /// Length in chars of a match starting at `at`, if any.
    fn matches(&self, text: &[char], at: usize) -> Option<usize> {
        if self.tokens.is_empty() {
            return None;
        }
        let mut pos = at;
        let last = self.tokens.len() - 1;
        for (index, token) in self.tokens.iter().enumerate() {
            match token {
                Token::Lit(ch) => {
                    if text.get(pos) != Some(ch) {
                        return None;
                    }
                    pos += 1;
                }
                Token::Boundary => {
                    // Boundary before the token; a trailing boundary also
                    // checks the character after the match.
                    let boundary = |c: Option<&char>| c.is_none_or(|c| !c.is_alphanumeric());
                    let before = at.checked_sub(1).and_then(|i| text.get(i));
                    if !boundary(before) {
                        return None;
                    }
                    if index == last && !boundary(text.get(pos)) {
                        return None;
                    }
                }
            }
        }
        Some(pos - at)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Rebrand {
    rules: Vec<Rule>,
}

#[derive(Deserialize)]
struct RawTable {
    #[serde(default)]
    rules: Vec<RawRule>,
}

#[derive(Deserialize)]
struct RawRule {
    #[serde(default)]
    pattern: String,
    #[serde(default)]
    replace: String,
}

impl Rebrand {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let table: RawTable = serde_json::from_str(json)?;
        Ok(Self::from_pairs(
            table
                .rules
                .iter()
                .map(|r| (r.pattern.as_str(), r.replace.as_str())),
        ))
    }

    pub fn from_pairs<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        Self {
            rules: pairs
                .filter(|(p, _)| !p.is_empty())
                .map(|(p, r)| Rule::compile(p, r))
                .collect(),
        }
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// Single rewrite point for every user-visible string.
    pub fn apply(&self, text: &str) -> String {
        if self.rules.is_empty() || text.is_empty() {
            return text.to_string();
        }
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len());
        let mut i = 0;
        'scan: while i < chars.len() {
            for rule in &self.rules {
                if let Some(len) = rule.matches(&chars, i) {
                    out.push_str(&rule.replace);
                    i += len;
                    continue 'scan;
                }
            }
            out.push(chars[i]);
            i += 1;
        }
        out
    }
}
