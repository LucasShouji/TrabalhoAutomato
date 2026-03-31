use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[derive(Debug)]
pub struct Automato<S, A>
where
    S: Eq + Hash + Clone,
    A: Eq + Hash + Clone,
{
    pub estados: HashSet<S>,                 // Q
    pub alfabeto: HashSet<A>,                // Σ
    pub transicoes: HashMap<(S, A), S>,      // δ
    pub estado_inicial: S,                   // q0
    pub estados_finais: HashSet<S>,          // F
}

impl<S, A> Automato<S, A>
where
    S: Eq + Hash + Clone,
    A: Eq + Hash + Clone,
{
    /// Construtor do autômato
    pub fn novo(
        estados: HashSet<S>,
        alfabeto: HashSet<A>,
        transicoes: HashMap<(S, A), S>,
        estado_inicial: S,
        estados_finais: HashSet<S>,
    ) -> Self {
        Self {
            estados,
            alfabeto,
            transicoes,
            estado_inicial,
            estados_finais,
        }
    }

    /// Função de transição δ
    fn transicao(&self, estado: &S, simbolo: &A) -> Option<S> {
        self.transicoes
            .get(&(estado.clone(), simbolo.clone()))
            .cloned()
    }

    /// Processa uma palavra (δ*)
    pub fn processar(&self, entrada: Vec<A>) -> bool {
        let mut estado_atual = self.estado_inicial.clone();

        // valida estado inicial
        if !self.estados.contains(&estado_atual) {
            return false;
        }

        for simbolo in entrada {
            // valida símbolo
            if !self.alfabeto.contains(&simbolo) {
                return false;
            }

            match self.transicao(&estado_atual, &simbolo) {
                Some(proximo) => estado_atual = proximo,
                None => return false,
            }
        }

        self.estados_finais.contains(&estado_atual)
    }

    /// Versão prática para strings (ex: "abba")
    pub fn processar_str(&self, entrada: &str) -> bool
    where
        A: From<char>,
    {
        let entrada_convertida: Vec<A> =
            entrada.chars().map(A::from).collect();

        self.processar(entrada_convertida)
    }
}