//Faz uso do arquivo automato.rs
mod automato;

//Faz o import da struct Automato e das bibliotecas
use automato::Automato;
use std::collections::{HashMap, HashSet};
use std::io;

fn main() {
    let estados = HashSet::from(["q0", "q1"]);
    let alfabeto = HashSet::from(['a', 'b']);

    let mut transicoes = HashMap::new();

    transicoes.insert(("q0", 'a'), "q1");
    transicoes.insert(("q1", 'a'), "q0");

    transicoes.insert(("q0", 'b'), "q0");
    transicoes.insert(("q1", 'b'), "q1");

    let estados_finais = HashSet::from(["q0"]);

    let automato = Automato::novo(
        estados,
        alfabeto,
        transicoes,
        "q0",
        estados_finais,
    );


    println!("Digite uma palavra:");
    
    let mut entrada = String::new();
    io::stdin().read_line(&mut entrada).unwrap();

    let entrada = entrada.trim();

    
    if automato.processar_str(entrada) {
        println!("Palavra ACEITA pelo autômato");
    } else {
        println!("Palavra REJEITADA pelo autômato");
    }
}