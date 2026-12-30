//! Minimal fuzzy search for the quick switcher (Cmd+O).

pub fn score(query: &str, target: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q: Vec<char> = query.to_lowercase().chars().collect();
    let t_low = target.to_lowercase();
    let t: Vec<char> = t_low.chars().collect();
    let (mut qi, mut score, mut last) = (0usize, 0i32, None::<usize>);
    for (ti, &tc) in t.iter().enumerate() {
        if qi < q.len() && tc == q[qi] {
            score += 10;
            match last {
                Some(l) if l + 1 == ti => score += 15,
                Some(l) => score -= (ti - l - 1).min(10) as i32,
                None => {}
            }
            if ti == 0 || matches!(t[ti - 1], ' ' | '-' | '_' | '/' | '.') {
                score += 12;
            }
            last = Some(ti);
            qi += 1;
        }
    }
    if qi < q.len() {
        return None;
    }
    if t_low.contains(&query.to_lowercase()) {
        score += 40;
    }
    if t_low.starts_with(&query.to_lowercase()) {
        score += 20;
    }
    Some(score - (t.len() as i32) / 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_better_matches_first() {
        let a = score("red", "Redes locales").unwrap();
        let b = score("red", "Apuntes de la UD3 sobre rendimiento").unwrap();
        assert!(a > b);
        assert!(score("xyz", "Redes").is_none());
    }
}
