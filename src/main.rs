mod afd;
use afd::AFD;
use std::collections::HashMap;

fn main() {
    let mut transicoes = HashMap::new();

    // q0 (par, par)
    transicoes.insert(("q0".into(), 'a'), "q1".into());
    transicoes.insert(("q0".into(), 'b'), "q2".into());

    // q1 (ímpar, par)
    transicoes.insert(("q1".into(), 'a'), "q0".into());
    transicoes.insert(("q1".into(), 'b'), "q3".into());

    // q2 (par, ímpar)
    transicoes.insert(("q2".into(), 'a'), "q3".into());
    transicoes.insert(("q2".into(), 'b'), "q0".into());

    // q3 (ímpar, ímpar)
    transicoes.insert(("q3".into(), 'a'), "q2".into());
    transicoes.insert(("q3".into(), 'b'), "q1".into());

    let afd = AFD::new(
        vec!["q0", "q1", "q2", "q3"],
        vec!['a', 'b'],
        transicoes,
        "q0",
        vec!["q0"],
    );

    let testes = vec![
        "", "aa", "bb", "aabb", "abab", "abba", "aaa", "abb", "aaaaaaaaaaaaaabbbbbbaaaaaaaaaaaaaaaaaabbbbbbbbaaaabbbbaaaabbaaaabbbbaaaabbaaaabbaabbbbbbbbbbbbbbbbbbbbbbbb", "c",
        "abb", "bba", "aaabb", "aabbc"
    ];

    for entrada in testes {
        println!(
            "Entrada: {:<6} -> {}",
            entrada,
            if afd.aceita(entrada) { "ACEITA" } else { "REJEITA" }
        );
    }
}