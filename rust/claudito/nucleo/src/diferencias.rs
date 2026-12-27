//! Las líneas que cambia una edición, como las cuenta `difflib` de Python.
use std::collections::HashMap;

/// `str.splitlines()`.
pub fn lineas(s: &str) -> Vec<&str> {
    let mut v = vec![];
    let (mut de, mut c) = (0, s.char_indices().peekable());
    while let Some((i, x)) = c.next() {
        if matches!(x, '\n' | '\r' | '\x0b' | '\x0c' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}') {
            v.push(&s[de..i]);
            if x == '\r' && c.peek().is_some_and(|p| p.1 == '\n') {
                c.next();
            }
            de = c.peek().map_or(s.len(), |p| p.0);
        }
    }
    if de < s.len() {
        v.push(&s[de..]);
    }
    v
}

/// (añadidas, quitadas).
pub fn cambiadas(a: &str, b: &str) -> (usize, usize) {
    let (a, b) = (lineas(a), lineas(b));
    let mut donde: HashMap<&str, Vec<usize>> = HashMap::new();
    for (j, l) in b.iter().enumerate() {
        donde.entry(l).or_default().push(j);
    }
    // El trozo igual más largo y, a cada lado, otra vez lo mismo.
    let (mut iguales, mut quedan) = (0, vec![(0, a.len(), 0, b.len())]);
    while let Some((a0, a1, b0, b1)) = quedan.pop() {
        let (mut mi, mut mj, mut largo) = (a0, b0, 0);
        let mut antes: HashMap<usize, usize> = HashMap::new();
        for (i, l) in a.iter().enumerate().take(a1).skip(a0) {
            let mut ahora = HashMap::new();
            for &j in donde.get(l).into_iter().flatten().filter(|j| (b0..b1).contains(*j)) {
                let k = j.checked_sub(1).and_then(|x| antes.get(&x)).copied().unwrap_or(0) + 1;
                ahora.insert(j, k);
                if k > largo {
                    (mi, mj, largo) = (i + 1 - k, j + 1 - k, k);
                }
            }
            antes = ahora;
        }
        if largo > 0 {
            iguales += largo;
            quedan.extend([(a0, mi, b0, mj), (mi + largo, a1, mj + largo, b1)]);
        }
    }
    (b.len() - iguales, a.len() - iguales)
}
