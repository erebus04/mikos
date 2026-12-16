//! Paketfassungen vergleichen wie pacman (`vercmp`). Teil von [`super`].

use super::*;

/// Vergleicht zwei Paketfassungen wie pacman (`vercmp`): Epoche, Fassung, dann – wenn beide eine
/// haben – das Release.
pub fn vercmp(a: &str, b: &str) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let (ea, va, ra) = split_evr(a);
    let (eb, vb, rb) = split_evr(b);
    rpmvercmp(ea, eb).then_with(|| rpmvercmp(va, vb)).then_with(|| match (ra, rb) {
        (Some(x), Some(y)) => rpmvercmp(x, y),
        _ => Ordering::Equal,
    })
}

pub(super) fn split_evr(s: &str) -> (&str, &str, Option<&str>) {
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    let (epoch, rest) = if s.as_bytes().get(digits) == Some(&b':') { (if digits == 0 { "0" } else { &s[..digits] }, &s[digits + 1..]) } else { ("0", s) };
    match rest.rfind('-') {
        Some(i) => (epoch, &rest[..i], Some(&rest[i + 1..])),
        None => (epoch, rest, None),
    }
}

/// Der Vergleich von Fassungsteilen aus RPM, wie ihn pacman übernommen hat.
pub(super) fn rpmvercmp(a: &str, b: &str) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut one, mut two, mut end1, mut end2) = (0, 0, 0, 0);
    while one < a.len() && two < b.len() {
        while one < a.len() && !a[one].is_ascii_alphanumeric() {
            one += 1;
        }
        while two < b.len() && !b[two].is_ascii_alphanumeric() {
            two += 1;
        }
        if one >= a.len() || two >= b.len() {
            break;
        }
        // verschieden lange Trenner: die mit dem kürzeren ist älter
        if one - end1 != two - end2 {
            return (one - end1).cmp(&(two - end2));
        }
        end1 = one;
        end2 = two;
        let numeric = a[one].is_ascii_digit();
        let same = |c: u8| if numeric { c.is_ascii_digit() } else { c.is_ascii_alphabetic() };
        while end1 < a.len() && same(a[end1]) {
            end1 += 1;
        }
        while end2 < b.len() && same(b[end2]) {
            end2 += 1;
        }
        // verschiedene Arten (Zahl gegen Buchstaben): Zahlen sind neuer
        if end2 == two {
            return if numeric { Ordering::Greater } else { Ordering::Less };
        }
        let (mut s1, mut s2) = (&a[one..end1], &b[two..end2]);
        if numeric {
            while s1.first() == Some(&b'0') {
                s1 = &s1[1..];
            }
            while s2.first() == Some(&b'0') {
                s2 = &s2[1..];
            }
            if s1.len() != s2.len() {
                return s1.len().cmp(&s2.len());
            }
        }
        match s1.cmp(s2) {
            Ordering::Equal => {}
            other => return other,
        }
        one = end1;
        two = end2;
    }
    if one >= a.len() && two >= b.len() {
        return Ordering::Equal;
    }
    // Ein übrig gebliebener Buchstabenteil ist nie neuer als nichts.
    let one_alpha = one < a.len() && a[one].is_ascii_alphabetic();
    let two_alpha = two < b.len() && b[two].is_ascii_alphabetic();
    if (one >= a.len() && !two_alpha) || one_alpha {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}
