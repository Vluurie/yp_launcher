use std::cmp::Ordering;

struct Version<'a> {
    core: Vec<u64>,
    pre: Option<&'a str>,
}

impl<'a> Version<'a> {
    fn parse(raw: &'a str) -> Option<Self> {
        let text = clean(raw);
        let text = text.split_once('+').map_or(text, |(head, _)| head);
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };
        let core = core
            .split('.')
            .map(|part| {
                part.bytes()
                    .all(|byte| byte.is_ascii_digit())
                    .then(|| part.parse::<u64>().ok())
                    .flatten()
            })
            .collect::<Option<Vec<u64>>>()?;
        Some(Self { core, pre })
    }

    fn order(&self, other: &Self) -> Ordering {
        let width = self.core.len().max(other.core.len());
        let part = |version: &Self, index: usize| version.core.get(index).copied().unwrap_or(0);
        (0..width)
            .map(|index| part(self, index).cmp(&part(other, index)))
            .find(|order| order.is_ne())
            .unwrap_or(Ordering::Equal)
            .then_with(|| match (self.pre, other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(left), Some(right)) => compare_pre(left, right),
            })
    }
}

fn clean(raw: &str) -> &str {
    let text = raw.trim();
    text.strip_prefix(['v', 'V']).unwrap_or(text)
}

fn compare_pre(left: &str, right: &str) -> Ordering {
    let mut lefts = left.split('.');
    let mut rights = right.split('.');
    loop {
        match (lefts.next(), rights.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(a), Some(b)) => {
                let order = match (a.parse::<u64>(), b.parse::<u64>()) {
                    (Ok(a), Ok(b)) => a.cmp(&b),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => a.cmp(b),
                };
                if order.is_ne() {
                    return order;
                }
            }
        }
    }
}

pub fn compare(left: &str, right: &str) -> Option<Ordering> {
    match (Version::parse(left), Version::parse(right)) {
        (Some(left), Some(right)) => Some(left.order(&right)),
        _ => clean(left)
            .eq_ignore_ascii_case(clean(right))
            .then_some(Ordering::Equal),
    }
}

pub fn nams_meets(wanted: &str, installed: &str) -> bool {
    fn parse(text: &str) -> Option<[u32; 3]> {
        let mut parts = text.trim().trim_start_matches('v').split('.');
        let mut out = [0u32; 3];
        for slot in &mut out {
            *slot = parts.next()?.trim().parse().ok()?;
        }
        Some(out)
    }
    match (parse(wanted), parse(installed)) {
        (Some(wanted), Some(installed)) => installed >= wanted,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_dotted_numbers_and_pre_releases() {
        assert_eq!(compare("1.2.0", "1.10"), Some(Ordering::Less));
        assert_eq!(compare("v2", "2.0.0"), Some(Ordering::Equal));
        assert_eq!(compare("1.0.0+build7", "1.0.0"), Some(Ordering::Equal));
        assert_eq!(compare("1.0.0-beta", "1.0.0"), Some(Ordering::Less));
        assert_eq!(compare("1.0.0-beta.2", "1.0.0-beta.11"), Some(Ordering::Less));
        assert_eq!(compare("1.0.0-alpha", "1.0.0-1"), Some(Ordering::Greater));
        assert_eq!(compare("1.1", "1.0.9"), Some(Ordering::Greater));
    }

    #[test]
    fn unreadable_versions_only_match_themselves() {
        assert_eq!(compare("Final", "final"), Some(Ordering::Equal));
        assert_eq!(compare("Final", "1.0"), None);
        assert_eq!(compare("1..2", "1.2"), None);
        assert_eq!(compare("+1", "1"), None);
    }

    #[test]
    fn nams_minimum_follows_the_nams_rule() {
        assert!(nams_meets("4.0.0", "4.0.1"));
        assert!(!nams_meets("4.1.0", "4.0.9"));
        assert!(nams_meets("v4.1.0", "4.1.0"));
        assert!(nams_meets("4.1", "1.0.0"));
        assert!(nams_meets("4.1.0", ""));
    }
}
