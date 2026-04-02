use std::collections::HashMap;

#[allow(dead_code)]
pub struct AFD {
    estados: Vec<String>,
    alfabeto: Vec<char>,
    transicoes: HashMap<(String, char), String>,
    estado_inicial: String,
    estados_finais: Vec<String>,
}

impl AFD {
    pub fn new(
        estados: Vec<&str>,
        alfabeto: Vec<char>,
        transicoes: HashMap<(String, char), String>,
        estado_inicial: &str,
        estados_finais: Vec<&str>,
    ) -> Self {
        Self {
            estados: estados.into_iter().map(String::from).collect(),
            alfabeto,
            transicoes,
            estado_inicial: estado_inicial.to_string(),
            estados_finais: estados_finais.into_iter().map(String::from).collect(),
        }
    }

    pub fn aceita(&self, entrada: &str) -> bool {
        let mut estado_atual = self.estado_inicial.clone();

        for simbolo in entrada.chars() {
            match self.transicoes.get(&(estado_atual.clone(), simbolo)) {
                Some(proximo) => estado_atual = proximo.clone(),
                None => return false,
            }
        }

        self.estados_finais.contains(&estado_atual)
    }
}